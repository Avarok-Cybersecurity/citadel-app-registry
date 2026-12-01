/** The App Registry Worker: GET /apps/list, /apps/r/<id>/<version> and /apps/a/<sha256>. */
import { WorkerAssetsStore, type AssetsFetcher } from './assets-store';
import { serve } from './serve';

export interface Env {
  ASSETS: AssetsFetcher;
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const reply = await serve(request.method, new URL(request.url).pathname, new WorkerAssetsStore(env.ASSETS));
    return new Response(reply.body, { status: reply.status, headers: reply.headers });
  },
};
