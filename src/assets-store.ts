/**
 * The RegistryStore over the Worker's static assets (decision D4). The assets are deployed with
 * `run_worker_first`, so nothing under them is served except through serve.ts; this reads them
 * through the ASSETS binding.
 */
import type { RegistryStore } from './store';

/** The part of the ASSETS binding this store uses. */
export interface AssetsFetcher {
  fetch(request: Request): Promise<Response>;
}

/** The binding resolves only the path; the origin is never contacted. */
const ASSETS_ORIGIN = 'https://assets.invalid';

export class WorkerAssetsStore implements RegistryStore {
  constructor(private readonly assets: AssetsFetcher) {}

  async get(key: string): Promise<Uint8Array | null> {
    const response = await this.assets.fetch(new Request(`${ASSETS_ORIGIN}/store/${key}`));
    if (response.status === 404) return null;
    if (!response.ok) throw new Error(`the asset store answered ${response.status} for ${key}`);
    return new Uint8Array(await response.arrayBuffer());
  }
}
