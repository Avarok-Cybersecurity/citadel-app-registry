/**
 * The Worker store against a stand-in for the ASSETS binding: the binding is the I/O boundary,
 * so this is the one place a fake replaces it, and it records each request so the paths read are
 * asserted rather than assumed.
 */
import { describe, expect, it } from 'vitest';
import { WorkerAssetsStore, type AssetsFetcher } from '../src/assets-store';

function assets(answers: Record<string, Response>): AssetsFetcher & { asked: string[] } {
  const asked: string[] = [];
  return {
    asked,
    async fetch(request: Request): Promise<Response> {
      const path = new URL(request.url).pathname;
      asked.push(path);
      return answers[path] ?? new Response(null, { status: 404 });
    },
  };
}

describe('WorkerAssetsStore', () => {
  it('reads a key from under store/', async () => {
    const binding = assets({ '/store/list.json': new Response('signed list') });
    const bytes = await new WorkerAssetsStore(binding).get('list.json');
    expect(new TextDecoder().decode(bytes ?? undefined)).toBe('signed list');
    expect(binding.asked).toEqual(['/store/list.json']);
  });

  it('answers null for a missing key and throws on any other failure', async () => {
    const binding = assets({ '/store/broken': new Response('', { status: 500 }) });
    const store = new WorkerAssetsStore(binding);
    expect(await store.get('missing')).toBeNull();
    await expect(store.get('broken')).rejects.toThrow('answered 500');
  });
});
