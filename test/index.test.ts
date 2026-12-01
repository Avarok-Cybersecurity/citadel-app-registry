/**
 * The Worker as Cloudflare calls it on its route, work.avarok.net/apps/*: the full URL arrives,
 * the /apps prefix included, and only the three registry paths are answered. Anything else under
 * /apps/ (the UI's old /apps/catalogue.json among them) is a 404 here, never the tenant Worker's.
 */
import { describe, expect, it } from 'vitest';
import worker from '../src/index';
import type { AssetsFetcher } from '../src/assets-store';

const ASSETS: AssetsFetcher = {
  async fetch(request: Request): Promise<Response> {
    const path = new URL(request.url).pathname;
    return path === '/store/list.json' ? new Response('{"list":"…","signature":"…"}') : new Response(null, { status: 404 });
  },
};

const get = (url: string): Promise<Response> => worker.fetch(new Request(url), { ASSETS });

describe('the Worker on work.avarok.net/apps/*', () => {
  it('answers the list at /apps/list', async () => {
    const response = await get('https://work.avarok.net/apps/list');
    expect([response.status, await response.text()]).toEqual([200, '{"list":"…","signature":"…"}']);
  });

  it('answers nothing else under /apps/', async () => {
    for (const path of ['/apps/catalogue.json', '/apps/', '/apps/store/list.json']) {
      expect((await get(`https://work.avarok.net${path}`)).status, path).toBe(404);
    }
  });
});
