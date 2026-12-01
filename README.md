# citadel-app-registry

The App Registry for Citadel Apps: a Cloudflare Worker that serves published app releases.

| Path | Answer |
| --- | --- |
| `GET /apps/list` | The list of apps, their versions and yanks, with the Registry Authority's signature over it. |
| `GET /apps/r/<id>/<version>` | A release: its manifest, the author's signature and the authority's countersignature. |
| `GET /apps/a/<sha256>` | A release file, named by the SHA-256 of its bytes. |

Readers verify the signatures themselves, with `citadel-app-signature`; the Worker serves a file
only if its bytes hash to the name it was asked by.

## Layout

- `src/store.ts`: `RegistryStore`, the only way the Worker reads anything, and its key layout.
- `src/route.ts`, `src/serve.ts`: the routes and answers, free of I/O.
- `src/assets-store.ts`: the store over the Worker's static assets (`registry/store/`).
- `test/memory-store.ts`: the in-memory store the tests use.

## Development

```sh
npm ci
npm run typecheck
npm test
```

## Licence

MIT OR Apache-2.0, at your option.
