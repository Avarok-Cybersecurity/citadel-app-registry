import { describe, expect, it } from 'vitest';
import { parseRoute, type Route } from '../src/route';
import { artefactKey, LIST_KEY, releaseKey } from '../src/store';
import layout from './layout-cases.json';

interface Case { route: string; kind: Route['kind']; id?: string; version?: string; sha256?: string; key: string }
const cases: Case[] = layout.cases as Case[];

function keyOf(route: Route): string {
  switch (route.kind) {
    case 'list': return LIST_KEY;
    case 'release': return releaseKey(route.id, route.version);
    case 'artefact': return artefactKey(route.sha256);
  }
}

describe('the shared layout', () => {
  it.each(cases)('$route reads $key', (c) => {
    const route = parseRoute(c.route);
    expect(route?.kind).toBe(c.kind);
    expect(route === null ? null : keyOf(route)).toBe(c.key);
  });
});
