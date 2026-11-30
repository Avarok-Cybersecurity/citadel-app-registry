/**
 * The registry's answers, given a store: pure apart from the store's reads.
 *
 * The list and releases are served as stored; their readers verify the authority's signatures
 * (citadel-app-signature). A file is served only if its bytes hash to the name it was asked by,
 * so a store that holds the wrong bytes answers 502 rather than passing them on.
 */
import { artefactKey, LIST_KEY, releaseKey, type RegistryStore } from './store';
import { parseRoute } from './route';

export interface Reply {
  status: number;
  headers: Record<string, string>;
  body: Uint8Array | null;
}

/** The list changes with each publish; a release and a file never change once published. */
export const LIST_CACHE = 'public, max-age=60';
export const IMMUTABLE_CACHE = 'public, max-age=31536000, immutable';

const JSON_TYPE = 'application/json';
const BYTES_TYPE = 'application/octet-stream';

function plain(status: number, text: string, extra: Record<string, string> = {}): Reply {
  return {
    status,
    headers: { 'content-type': 'text/plain; charset=utf-8', 'cache-control': 'no-store', ...extra },
    body: new TextEncoder().encode(text),
  };
}

function found(body: Uint8Array, type: string, cache: string): Reply {
  return {
    status: 200,
    headers: { 'content-type': type, 'cache-control': cache, 'x-content-type-options': 'nosniff' },
    body,
  };
}

export async function sha256Hex(bytes: Uint8Array): Promise<string> {
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
  return Array.from(digest, (b) => b.toString(16).padStart(2, '0')).join('');
}

export async function serve(method: string, pathname: string, store: RegistryStore): Promise<Reply> {
  if (method !== 'GET' && method !== 'HEAD') return plain(405, 'GET or HEAD only', { allow: 'GET, HEAD' });
  const route = parseRoute(pathname);
  if (route === null) return plain(404, 'not found');
  const reply = await answer(route, store);
  return method === 'HEAD' ? { ...reply, body: null } : reply;
}

async function answer(route: NonNullable<ReturnType<typeof parseRoute>>, store: RegistryStore): Promise<Reply> {
  switch (route.kind) {
    case 'list': {
      const list = await store.get(LIST_KEY);
      return list === null ? plain(503, 'no list is published') : found(list, JSON_TYPE, LIST_CACHE);
    }
    case 'release': {
      const release = await store.get(releaseKey(route.id, route.version));
      return release === null ? plain(404, 'not found') : found(release, JSON_TYPE, IMMUTABLE_CACHE);
    }
    case 'artefact': {
      const bytes = await store.get(artefactKey(route.sha256));
      if (bytes === null) return plain(404, 'not found');
      if ((await sha256Hex(bytes)) !== route.sha256) return plain(502, 'the stored file does not match its digest');
      return found(bytes, BYTES_TYPE, IMMUTABLE_CACHE);
    }
  }
}
