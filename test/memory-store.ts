/** The in-memory RegistryStore the tests use: the same interface as the Worker's, no I/O. */
import type { RegistryStore } from '../src/store';

export class MemoryStore implements RegistryStore {
  readonly reads: string[] = [];
  constructor(private readonly entries: Map<string, Uint8Array> = new Map()) {}

  put(key: string, bytes: Uint8Array): this {
    this.entries.set(key, bytes);
    return this;
  }

  async get(key: string): Promise<Uint8Array | null> {
    this.reads.push(key);
    return this.entries.get(key) ?? null;
  }
}
