import { useEffect, useState } from 'react';
import { loadAssetIndex } from '../services/valorant-assets.mjs';
import type { AssetIndex } from '../services/valorant-assets.d.mts';

let shared: Promise<AssetIndex | null> | null = null;

/** Official agent and rank artwork; null until loaded or when offline (callers fall back to original glyphs). */
export function useValorantAssets(): AssetIndex | null {
  const [index, setIndex] = useState<AssetIndex | null>(null);
  useEffect(() => {
    let live = true;
    shared ??= loadAssetIndex(async (path) => {
      const response = await fetch('https://valorant-api.com' + path, {
        headers: { Accept: 'application/json' },
      });
      if (!response.ok) throw new Error('asset index ' + response.status);
      return response.json();
    }, Date.now());
    void shared.then((value) => {
      if (live) setIndex(value);
    });
    return () => {
      live = false;
    };
  }, []);
  return index;
}
