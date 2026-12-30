import React, { useEffect, useState } from "react";
import { Glass } from "glisse";
import { IS_ANDROID } from "../platform/is-android.js";

// Refraction runs an SVG lens over the whole backdrop; on a phone that stutters, so it keeps plain glass.
const DEFAULT_TIER = IS_ANDROID ? "frost" : "refraction";

/** Spike-only adapter. Refraction is enabled only for the selected owner measurement tier. */
export function GlassSurface({ className = "", children, ...props }) {
  const [tier, setTier] = useState(() => document.documentElement.dataset.aoneGlassTier || DEFAULT_TIER);

  useEffect(() => {
    const updateTier = event => {
      const next = event.detail?.tier;
      if (next === "flat" || next === "frost" || next === "refraction") setTier(next);
    };
    window.addEventListener("aone-glass-tier-change", updateTier);
    return () => window.removeEventListener("aone-glass-tier-change", updateTier);
  }, []);

  const classes = ("glass-surface " + className).trim();
  if (tier === "refraction") {
    return <Glass className={classes} data-glass-tier={tier} {...props}>{children}</Glass>;
  }
  return <div className={classes} data-glass-tier={tier} {...props}>{children}</div>;
}
