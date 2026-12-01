//! The publish pipeline's one step with I/O: fetch and verify the live registry, mirror it into
//! `--out`, then add a release (or a yank) assembled by the pure library, so a deploy of `--out`
//! serves everything that was served before and the new publication.
//!
//! URL is the registry's base, ending in /apps (https://work.avarok.net/apps).
//!
//!   registry-publish release --registry URL --authority-key FILE --bundle DIR --out DIR [--first-list]
//!   registry-publish yank    --registry URL --authority-key FILE --app ID --version V --reason TEXT --out DIR
//!   registry-publish public-key    (the public key of the seed, to compare with authority.pub)
//!
//! The authority's seed is read from CITADEL_REGISTRY_AUTHORITY_MLDSA_SEED (hex) and must derive the
//! pinned public key in `--authority-key`. A bundle holds manifest.json, app.mldsa.sig and files/.

use citadel_app_registry_publish::layout::{
    artefact_key, artefact_url, list_url, release_key, release_url, LIST_KEY,
};
use citadel_app_registry_publish::publish::{publish, yank, Publication};
use citadel_app_registry_publish::submission::{named_files, Submission};
use citadel_app_signature::{sha256, AppSigningKey};
use citadel_workspace_types::apps_manifest::AppManifest;
use citadel_workspace_types::apps_registry::{
    accept_list, RegistryList, SignedList, SignedRelease,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use zeroize::Zeroizing;

const SEED_ENV: &str = "CITADEL_REGISTRY_AUTHORITY_MLDSA_SEED";
const UNSET: &str = "UNSET";
type Fail = String;

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("registry-publish: {why}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<(), Fail> {
    let (command, flags) = args
        .split_first()
        .ok_or("a command: release, yank or public-key")?;
    if command == "public-key" {
        println!("{}", authority_from_env()?.public_key_hex());
        return Ok(());
    }
    let flag = |name: &str| -> Result<String, Fail> {
        let at = flags
            .iter()
            .position(|a| a == name)
            .ok_or(format!("{name} is required"))?;
        flags
            .get(at + 1)
            .cloned()
            .ok_or(format!("{name} needs a value"))
    };
    let registry = flag("--registry")?.trim_end_matches('/').to_string();
    let out = PathBuf::from(flag("--out")?);
    let pinned = read_text(Path::new(&flag("--authority-key")?))?;
    let pinned = pinned.trim();
    if pinned == UNSET {
        return Err(
            "the Registry Authority key is not pinned yet (authority.pub holds UNSET)".into(),
        );
    }
    let seed =
        Zeroizing::new(std::env::var(SEED_ENV).map_err(|_| format!("{SEED_ENV} is not set"))?);
    let authority =
        AppSigningKey::from_seed_hex(&seed).map_err(|why| format!("{SEED_ENV}: {why}"))?;
    if authority.public_key_hex() != pinned {
        return Err(format!(
            "{SEED_ENV} is not the seed of the pinned authority key"
        ));
    }
    let current = current_list(&registry, pinned, flags.iter().any(|a| a == "--first-list"))?;
    if let Some(list) = &current {
        mirror(&registry, list, &out)?;
    }
    let publication = match command.as_str() {
        "release" => publish(
            &authority,
            current.as_ref(),
            &bundle(Path::new(&flag("--bundle")?))?,
        ),
        "yank" => {
            let list = current.as_ref().ok_or("there is no list to yank from")?;
            yank(
                &authority,
                list,
                &flag("--app")?,
                &flag("--version")?,
                &flag("--reason")?,
            )
        }
        other => return Err(format!("unknown command {other}")),
    }
    .map_err(|why| format!("refused: {why:?}"))?;
    write_publication(&out, &publication)
}

fn authority_from_env() -> Result<AppSigningKey, Fail> {
    let seed =
        Zeroizing::new(std::env::var(SEED_ENV).map_err(|_| format!("{SEED_ENV} is not set"))?);
    AppSigningKey::from_seed_hex(&seed).map_err(|why| format!("{SEED_ENV}: {why}"))
}

/// The live list, verified under the pinned key; none only when `--first-list` says there is none.
fn current_list(registry: &str, pinned: &str, first: bool) -> Result<Option<RegistryList>, Fail> {
    match (get(&list_url(registry))?, first) {
        (None, true) => Ok(None),
        (None, false) => {
            Err("the registry has no list; pass --first-list for the first publication".into())
        }
        (Some(_), true) => {
            Err("--first-list was passed but the registry already has a list".into())
        }
        (Some(bytes), false) => {
            let signed: SignedList =
                serde_json::from_slice(&bytes).map_err(|why| why.to_string())?;
            accept_list(pinned, &signed, None)
                .map(Some)
                .map_err(|why| why.to_string())
        }
    }
}

/// Every release and file `list` names, fetched and written under `out`, each file checked.
fn mirror(registry: &str, list: &RegistryList, out: &Path) -> Result<(), Fail> {
    for app in &list.apps {
        for listed in &app.versions {
            let key = release_key(&app.id, &listed.version);
            let bytes = get(&release_url(registry, &app.id, &listed.version))?
                .ok_or(format!("{key} is listed but not served"))?;
            let release: SignedRelease =
                serde_json::from_slice(&bytes).map_err(|why| why.to_string())?;
            if hex::encode(sha256(release.manifest.as_bytes())) != listed.manifest_sha256 {
                return Err(format!("{key} does not hold the manifest the list names"));
            }
            write(out, &key, &bytes)?;
            let manifest = AppManifest::from_bytes(release.manifest.as_bytes())
                .map_err(|why| why.to_string())?;
            for digest in named_files(&manifest) {
                let file = get(&artefact_url(registry, &digest))?
                    .ok_or(format!("file {digest} is not served"))?;
                if hex::encode(sha256(&file)) != digest {
                    return Err(format!("file {digest} does not match its digest"));
                }
                write(out, &artefact_key(&digest), &file)?;
            }
        }
    }
    Ok(())
}

fn bundle(dir: &Path) -> Result<Submission, Fail> {
    let read = |name: &str| std::fs::read(dir.join(name)).map_err(|why| format!("{name}: {why}"));
    let mut files = BTreeMap::new();
    collect(&dir.join("files"), "", &mut files)?;
    Ok(Submission {
        manifest: read("manifest.json")?,
        author_signature: String::from_utf8(read("app.mldsa.sig")?)
            .map_err(|_| "app.mldsa.sig is not text")?
            .trim()
            .to_string(),
        files,
    })
}

fn collect(dir: &Path, prefix: &str, files: &mut BTreeMap<String, Vec<u8>>) -> Result<(), Fail> {
    for entry in std::fs::read_dir(dir).map_err(|why| format!("{}: {why}", dir.display()))? {
        let entry = entry.map_err(|why| why.to_string())?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| "a file name is not UTF-8")?;
        let path = format!("{prefix}{name}");
        if entry.file_type().map_err(|why| why.to_string())?.is_dir() {
            collect(&entry.path(), &format!("{path}/"), files)?;
        } else {
            files.insert(
                path,
                std::fs::read(entry.path()).map_err(|why| why.to_string())?,
            );
        }
    }
    Ok(())
}

fn write_publication(out: &Path, publication: &Publication) -> Result<(), Fail> {
    for (key, bytes) in &publication.files {
        write(out, key, bytes)?;
    }
    println!(
        "list_version {} written to {}",
        publication.list.list_version,
        out.join(LIST_KEY).display()
    );
    Ok(())
}

fn write(out: &Path, key: &str, bytes: &[u8]) -> Result<(), Fail> {
    let path = out.join(key);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|why| format!("{}: {why}", parent.display()))?;
    }
    std::fs::write(&path, bytes).map_err(|why| format!("{}: {why}", path.display()))
}

fn read_text(path: &Path) -> Result<String, Fail> {
    std::fs::read_to_string(path).map_err(|why| format!("{}: {why}", path.display()))
}

/// The body at `url`, or none for a 404 or 503 (nothing published there).
fn get(url: &str) -> Result<Option<Vec<u8>>, Fail> {
    match ureq::get(url).call() {
        Ok(response) => {
            let mut body = Vec::new();
            std::io::Read::read_to_end(&mut response.into_reader(), &mut body)
                .map_err(|why| why.to_string())?;
            Ok(Some(body))
        }
        Err(ureq::Error::Status(404 | 503, _)) => Ok(None),
        Err(why) => Err(format!("{url}: {why}")),
    }
}
