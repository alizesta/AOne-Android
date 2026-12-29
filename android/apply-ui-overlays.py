#!/usr/bin/env python3
"""Apply Android-only UI overlays after syncing shared upstream sources."""
from __future__ import annotations

import argparse
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
CSS_OVERLAY = r"""

/* Android overlay: keep Settings, Memory and Voice navigation in one frame. */
html .aone-app .aone-settings__navigation-frame {
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  align-items: stretch;
  gap: .25rem;
  width: 8.5rem;
  padding: .35rem;
  border: 1px solid var(--aone-border, rgba(152,129,71,.35));
  border-radius: .8rem;
  background: color-mix(in srgb, var(--aone-surface, #111) 82%, transparent);
}
html .aone-app .aone-settings__navigation-frame > .aone-glass-tabs {
  width: 100%;
  padding: 0;
  gap: .25rem;
  border: 0;
  border-radius: 0;
  background: transparent;
}
html .aone-app .aone-settings__navigation-frame button {
  box-sizing: border-box;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100% !important;
  min-width: 0 !important;
  height: 2.2rem;
  min-height: 2.2rem;
  margin: 0 !important;
  padding: .3rem .4rem !important;
  border-radius: .5rem;
  font-size: .76rem !important;
  line-height: 1.2;
  text-align: center;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
html .aone-app .aone-settings-memory {
  display: flex;
  flex-direction: column;
  gap: .25rem;
  margin: 0;
}
html .aone-app .aone-settings-memory button {
  gap: .4rem;
  border: 1px solid var(--aone-border, rgba(152,129,71,.25));
  color: inherit;
  background: color-mix(in srgb, var(--aone-surface, #111) 70%, transparent);
  cursor: pointer;
}
@media (max-width: 860px) {
  html .aone-app .aone-settings__navigation-frame {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    align-items: stretch;
    width: 100%;
    gap: .3rem;
    padding: .35rem;
  }
  html .aone-app .aone-settings__navigation-frame > .aone-glass-tabs {
    display: grid !important;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    grid-auto-rows: 2.2rem;
    grid-column: 1 / -1;
    width: 100%;
    gap: .3rem;
  }
  html .aone-app .aone-settings-memory {
    display: contents;
  }
  html .aone-app .aone-settings-memory button {
    width: 100% !important;
  }
}
"""


def replace_once(text: str, old: str, new: str, label: str) -> str:
    if new in text:
        return text
    count = text.count(old)
    if count != 1:
        raise RuntimeError(f"{label}: expected one upstream anchor, found {count}")
    return text.replace(old, new, 1)


def upstream_has_navigation(root: Path) -> bool:
    """Upstream now ships Memory and Voice tabs itself, so no overlay is needed."""
    return (root / "ui/src/SettingsSidebar.jsx").exists()


def transform(root: Path) -> None:
    if upstream_has_navigation(root):
        return
    app_path = root / "ui/src/App.jsx"
    app = app_path.read_text(encoding="utf-8")
    app = replace_once(
        app,
        '          <div className="aone-settings-memory">',
        '          <SettingsPage lang={locale} navigationActions={<div className="aone-settings-memory">',
        "App.jsx open wrapper",
    )
    app = replace_once(
        app,
        '          </div>\n          <SettingsPage lang={locale} /></div></Suspense> :',
        '          </div>} /></div></Suspense> :',
        "App.jsx close wrapper",
    )
    app_path.write_text(app, encoding="utf-8")

    page_path = root / "ui/src/pages/SettingsPage.jsx"
    page = page_path.read_text(encoding="utf-8")
    page = replace_once(
        page,
        'export default function SettingsPage({ lang = "en" }) {',
        'export default function SettingsPage({ lang = "en", navigationActions = null }) {',
        "SettingsPage props",
    )
    page = replace_once(
        page,
        'initialGroup="appearance" />',
        'initialGroup="appearance" navigationActions={navigationActions} />',
        "SettingsPage workspace prop",
    )
    page_path.write_text(page, encoding="utf-8")

    index_path = root / "ui/packages/settings/src/index.tsx"
    index = index_path.read_text(encoding="utf-8")
    index = replace_once(
        index,
        'import type { CSSProperties } from "react";',
        'import type { CSSProperties, ReactNode } from "react";',
        "settings ReactNode import",
    )
    index = replace_once(
        index,
        '  domainClient?: SettingsDomainClient;\n}',
        '  domainClient?: SettingsDomainClient;\n  navigationActions?: ReactNode;\n}',
        "SettingsWorkspaceProps",
    )
    index = replace_once(
        index,
        '  client, characterId, initialGroup = "appearance", visibleGroups, domainClient\n',
        '  client, characterId, initialGroup = "appearance", visibleGroups, domainClient, navigationActions\n',
        "SettingsWorkspace destructuring",
    )
    index = replace_once(
        index,
        '    <GlassTabs label={fa ? "بخش‌های تنظیمات" : "Settings sections"} value={group}\n'
        '      onChange={next => setGroup(next as SettingGroup | "help")}\n'
        '      items={tabs} />',
        '    <div className="aone-settings__navigation-frame">\n'
        '      <GlassTabs label={fa ? "بخش‌های تنظیمات" : "Settings sections"} value={group}\n'
        '        onChange={next => setGroup(next as SettingGroup | "help")}\n'
        '        items={tabs} />\n'
        '      {navigationActions}\n'
        '    </div>',
        "SettingsWorkspace navigation frame",
    )
    index_path.write_text(index, encoding="utf-8")

    css_path = root / "ui/src/ui-fixes.css"
    css = css_path.read_text(encoding="utf-8")
    if "Android overlay: keep Settings, Memory and Voice navigation in one frame." not in css:
        css_path.write_text(css.rstrip() + "\n" + CSS_OVERLAY.lstrip(), encoding="utf-8")


def check(root: Path) -> None:
    if upstream_has_navigation(root):
        return
    required = {
        "ui/src/App.jsx": ['<SettingsPage lang={locale} navigationActions={<div className="aone-settings-memory">', '</div>} /></div></Suspense> :'],
        "ui/src/pages/SettingsPage.jsx": ['navigationActions = null', 'navigationActions={navigationActions}'],
        "ui/packages/settings/src/index.tsx": ['navigationActions?: ReactNode', 'domainClient, navigationActions', 'aone-settings__navigation-frame'],
        "ui/src/ui-fixes.css": ['Android overlay: keep Settings, Memory and Voice navigation in one frame.', '.aone-settings__navigation-frame button'],
    }
    for relative, markers in required.items():
        content = (root / relative).read_text(encoding="utf-8")
        missing = [marker for marker in markers if marker not in content]
        if missing:
            raise RuntimeError(f"{relative}: overlay verification failed ({len(missing)} missing markers)")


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
        print(f"Android UI overlay failed: {error}", file=sys.stderr)
        return 1
    print("Android Settings navigation overlay: verified" if args.check else "Android Settings navigation overlay: applied and verified")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
