import { describe, expect, it } from 'vitest';
import { IMMUTABLE_CACHE, LIST_CACHE, serve, sha256Hex } from '../src/serve';
import { artefactKey, LIST_KEY, releaseKey } from '../src/store';
import { MemoryStore } from './memory-store';

const bytes = (text: string): Uint8Array => new TextEncoder().encode(text);
const text = (body: Uint8Array | null): string => new TextDecoder().decode(body ?? new Uint8Array());

async function stocked(): Promise<{ store: MemoryStore; sha: string; file: Uint8Array }> {
  const file = bytes('\0asm module bytes');
  const sha = await sha256Hex(file);
  const store = new MemoryStore()
    .put(LIST_KEY, bytes('{"list":"…","signature":"…"}'))
    .put(releaseKey('net.avarok.compute-pool', '1.0.0'), bytes('{"manifest":"…"}'))
    .put(artefactKey(sha), file);
  return { store, sha, file };
}

describe('serve', () => {
  it('serves the list, a release and a file from the store', async () => {
    const { store, sha, file } = await stocked();
    const list = await serve('GET', '/apps/list', store);
    expect([list.status, list.headers['cache-control'], text(list.body)]).toEqual([200, LIST_CACHE, '{"list":"…","signature":"…"}']);
    const release = await serve('GET', '/apps/r/net.avarok.compute-pool/1.0.0', store);
    expect([release.status, release.headers['cache-control'], release.headers['content-type']]).toEqual([200, IMMUTABLE_CACHE, 'application/json']);
    const artefact = await serve('GET', `/apps/a/${sha}`, store);
    expect([artefact.status, artefact.body]).toEqual([200, file]);
  });

  it('refuses a file whose stored bytes do not hash to its name', async () => {
    const { store, sha } = await stocked();
    store.put(artefactKey(sha), bytes('other bytes'));
    const reply = await serve('GET', `/apps/a/${sha}`, store);
    expect(reply.status).toBe(502);
    expect(text(reply.body)).not.toContain('other bytes');
  });

  it('answers 404 for what the store does not hold, 503 before any list is published', async () => {
    const { store } = await stocked();
    expect((await serve('GET', '/apps/r/net.avarok.compute-pool/9.9.9', store)).status).toBe(404);
    expect((await serve('GET', `/apps/a/${'00'.repeat(32)}`, store)).status).toBe(404);
    expect((await serve('GET', '/apps/list', new MemoryStore())).status).toBe(503);
  });

  it('reads nothing for a path or method it refuses', async () => {
    const { store } = await stocked();
    expect((await serve('GET', '/apps/r/../list.json', store)).status).toBe(404);
    const post = await serve('POST', '/apps/list', store);
    expect([post.status, post.headers.allow]).toEqual([405, 'GET, HEAD']);
    expect(store.reads).toEqual([]);
  });

  it('answers HEAD as GET without a body', async () => {
    const { store } = await stocked();
    const head = await serve('HEAD', '/apps/list', store);
    expect([head.status, head.body]).toEqual([200, null]);
  });
});
