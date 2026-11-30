/**
 * Where the registry's bytes live (decision D4). Every read the Worker makes goes through this
 * interface, so the routing and checking in serve.ts stay free of I/O and are tested against
 * an in-memory store.
 *
 * Keys are the paths below `store/` in the deployed static assets:
 *   list.json                 the list and the authority's signature over it (GET /apps/list)
 *   r/<id>/<version>.json     a release: manifest, author signature, countersignature
 *   a/<sha256>                a release file, named by the SHA-256 of its bytes
 */
export interface RegistryStore {
  /** The bytes at `key`, or null when there are none. Any other failure throws. */
  get(key: string): Promise<Uint8Array | null>;
}

export const LIST_KEY = 'list.json';

export function releaseKey(id: string, version: string): string {
  return `r/${id}/${version}.json`;
}

export function artefactKey(sha256: string): string {
  return `a/${sha256}`;
}
