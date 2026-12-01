import { describe, expect, it } from 'vitest';
import { parseRoute } from '../src/route';

const SHA = 'ab'.repeat(32);

describe('parseRoute', () => {
  it('answers the three paths', () => {
    expect(parseRoute('/apps/list')).toEqual({ kind: 'list' });
    expect(parseRoute('/apps/r/net.avarok.compute-pool/1.2.3')).toEqual({ kind: 'release', id: 'net.avarok.compute-pool', version: '1.2.3' });
    expect(parseRoute(`/apps/a/${SHA}`)).toEqual({ kind: 'artefact', sha256: SHA });
  });

  it('refuses any path that could name another store key', () => {
    for (const path of [
      '/apps/list/', '/apps/list.json', '/apps/r/net.avarok.x', '/apps/r/net.avarok.x/1.2.3/extra',
      '/apps/r/../list/1.2.3', '/apps/r/net.avarok.x/../../a', '/apps/r/Net.Avarok.X/1.2.3', '/apps/r/avarok/1.2.3',
      '/apps/r/net.avarok.x/01.2.3', '/apps/r/net.avarok.x/1.2', '/apps/r/net.avarok.x/1.2.3-beta',
      '/apps/r/net..avarok/1.2.3', `/apps/r/${'a.'.repeat(64)}b/1.2.3`, `/apps/a/${SHA.toUpperCase()}`,
      `/apps/a/${SHA}0`, `/apps/a/${SHA}/`, '/apps/a/', '/store/list.json', '/', '',
    ]) {
      expect(parseRoute(path), path).toBeNull();
    }
  });
});
