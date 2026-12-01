/**
 * The three paths the registry answers, parsed without I/O. A path is accepted only in its plain
 * form, so no request can name a store key outside the three shapes in store.ts. The app id's
 * full grammar belongs to citadel-app-id; this only admits the characters that grammar allows,
 * and an id it would refuse simply has no release in the store.
 */
export type Route =
  | { kind: 'list' }
  | { kind: 'release'; id: string; version: string }
  | { kind: 'artefact'; sha256: string };

const ID = /^[a-z0-9]+(?:-[a-z0-9]+)*(?:\.[a-z0-9]+(?:-[a-z0-9]+)*)+$/;
const VERSION = /^(?:0|[1-9][0-9]{0,8})\.(?:0|[1-9][0-9]{0,8})\.(?:0|[1-9][0-9]{0,8})$/;
const MAX_ID_LENGTH = 128;

export function parseRoute(pathname: string): Route | null {
  if (pathname === '/apps/list') return { kind: 'list' };
  const release = /^\/apps\/r\/([^/]+)\/([^/]+)$/.exec(pathname);
  if (release !== null) {
    const [, id = '', version = ''] = release;
    const ok = id.length <= MAX_ID_LENGTH && ID.test(id) && VERSION.test(version);
    return ok ? { kind: 'release', id, version } : null;
  }
  const artefact = /^\/apps\/a\/([0-9a-f]{64})$/.exec(pathname);
  return artefact?.[1] === undefined ? null : { kind: 'artefact', sha256: artefact[1] };
}
