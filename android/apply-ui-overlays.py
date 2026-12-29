#!/usr/bin/env python3
"""Reapply Android-only Settings navigation after syncing shared upstream UI."""
from __future__ import annotations

import argparse
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
CSS_OVERLAY = r"""
/* Android: retain the original compact, single-column Settings list.
   Memory and Voice stay immediately below Appearance, as in the earlier Android UI. */
html.aone-android .aone-app .aone-settings-sidenav.is-inline {
  display: flex !important;
  flex: 0 0 auto;
  flex-direction: column !important;
  align-items: center;
  justify-content: flex-start;
  gap: 6px;
  width: 100%;
  max-width: 100%;
  min-width: 0;
  min-height: 0;
  padding: 2px 0;
  overflow: visible;
}
html.aone-android .aone-app .aone-settings-sidenav.is-inline button {
  display: flex !important;
  flex: 0 0 44px !important;
  flex-direction: row !important;
  align-items: center;
  justify-content: flex-start;
  gap: 10px;
  width: min(100%, 260px) !important;
  max-width: 100%;
  min-width: 0;
  min-height: 44px !important;
  height: 44px !important;
  margin: 0 !important;
  padding: 0 16px !important;
  border: 1px solid rgba(194,46,83,.3);
  border-radius: 12px;
  background: rgba(194,46,83,.08);
  color: inherit;
  font-family: inherit;
  font-size: .92rem !important;
  line-height: 1.2;
  text-align: start;
  white-space: normal;
}
html.aone-android .aone-app .aone-settings-sidenav.is-inline button:nth-of-type(1) { order: 0; }
html.aone-android .aone-app .aone-settings-sidenav.is-inline button:nth-of-type(6),
html.aone-android .aone-app .aone-settings-sidenav.is-inline button:nth-of-type(7) { order: 1; }
html.aone-android .aone-app .aone-settings-sidenav.is-inline button:nth-of-type(n+2):not(:nth-of-type(6)):not(:nth-of-type(7)) { order: 2; }
html.aone-android .aone-app .aone-settings-sidenav.is-inline button span {
  display: block;
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
  overflow-wrap: normal;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-align: start;
}
html.aone-android .aone-app .aone-settings-sidenav.is-inline .aone-settings-sidenav__icon {
  display: block;
  flex: 0 0 20px;
  width: 20px;
  height: 20px;
  max-width: 20px;
  max-height: 20px;
}
/* mobile.css re-enables GlassTabs with an equally specific rule; Android must have one navigator only. */
html.aone-android .aone-app .aone-settings > .aone-glass-tabs {
  display: none !important;
}
"""

MARKER = "/* Android: retain the original compact, single-column Settings list."


def overlay_path(root: Path) -> Path:
    return root / "ui/src/settings-sidebar.css"


def transform(root: Path) -> None:
    path = overlay_path(root)
    css = path.read_text(encoding="utf-8")
    marker_at = css.find(MARKER)
    if marker_at >= 0:
        css = css[:marker_at].rstrip()
    css = css.rstrip() + "\n\n" + CSS_OVERLAY.strip() + "\n"
    path.write_text(css, encoding="utf-8")


def check(root: Path) -> None:
    css = overlay_path(root).read_text(encoding="utf-8")
    required = (
        MARKER,
        "flex-direction: column !important",
        "flex: 0 0 44px !important",
        "nth-of-type(6)",
        "nth-of-type(7)",
        "html.aone-android .aone-app .aone-settings > .aone-glass-tabs",
        "display: none !important",
    )
    missing = [item for item in required if item not in css]
    if missing:
        raise RuntimeError(f"Android Settings overlay missing {len(missing)} required markers")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    try:
        if args.check:
            check(args.root)
        else:
            transform(args.root)
            check(args.root)
    except (OSError, RuntimeError) as error:
        print(f"Android Settings overlay failed: {error}", file=sys.stderr)
        return 1
    print("Android Settings overlay: verified" if args.check else "Android Settings overlay: applied and verified")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
