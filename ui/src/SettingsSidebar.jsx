import React, { useEffect, useState } from "react";
import { createPortal } from "react-dom";
import "./settings-sidebar.css";

// Labels mirror the SettingsWorkspace groups; its own tab row is hidden by settings-sidebar.css.
const TABS = [
  ["appearance", "ظاهر", "Appearance"],
  ["assistant", "دستیار و هوش مصنوعی", "Assistant & AI"],
  ["connections", "کلیدها", "Keys"],
  ["eye", "چشم و بینایی", "Eye & vision"],
  ["skills", "مهارت‌ها", "Skills"],
  ["memories", "حافظه", "Memories"],
  ["voice", "صدا", "Voice"],
  ["shortcuts", "کلیدهای میانبر", "Shortcuts"],
  ["help", "راهنما و درباره", "Help & About"]
];

// Desktop mounts the tabs inside the sidebar; Android has a bottom bar, so they stay above the page.
export default function SettingsSidebar({ fa, value, onSelect, inline }) {
  const [slot, setSlot] = useState(null);
  useEffect(() => { setSlot(document.getElementById("aone-side-conversations")); }, []);
  const nav = <div className={"aone-settings-sidenav" + (inline ? " is-inline" : "")} dir={fa ? "rtl" : "ltr"}>
    {TABS.map(([id, faLabel, enLabel]) => <button key={id} type="button"
      aria-current={value === id ? "page" : undefined} onClick={() => onSelect(id)}>{fa ? faLabel : enLabel}</button>)}
  </div>;
  if (inline) return nav;
  return slot ? createPortal(nav, slot) : null;
}
