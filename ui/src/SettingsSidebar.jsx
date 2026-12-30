import React, { useEffect, useState } from "react";
import { createPortal } from "react-dom";

// Keep the settings navigation self-contained; each symbol is an inline SVG.
const ICONS = {
  appearance: <>
    <circle cx="12" cy="12" r="3.5" />
    <path d="M12 3v2.1m0 13.8V21M3 12h2.1m13.8 0H21M5.64 5.64l1.49 1.49m9.74 9.74 1.49 1.49m0-12.72-1.49 1.49m-9.74 9.74-1.49 1.49" />
  </>,
  assistant: <>
    <path d="M12 5.2A3.2 3.2 0 0 0 6 6.5a3.4 3.4 0 0 0-1 5.9 3.5 3.5 0 0 0 2 5.7A3.2 3.2 0 0 0 12 19.8m0-14.6A3.2 3.2 0 0 1 18 6.5a3.4 3.4 0 0 1 1 5.9 3.5 3.5 0 0 1-2 5.7A3.2 3.2 0 0 1 12 19.8m0-14.6v14.6" />
    <path d="m8.8 10.6 2.1 1.4m4.3-1.4-2.1 1.4M8.8 15.4l2.1-1.2m4.3 1.2-2.1-1.2" />
  </>,
  connections: <>
    <circle cx="9" cy="10" r="5" />
    <path d="m12.6 13.6 6.9 6.9m-2.3-2.3 2.3-2.3m-4.6 0 2.3-2.3" />
  </>,
  eye: <>
    <path d="M2.5 12s3.5-6 9.5-6 9.5 6 9.5 6-3.5 6-9.5 6-9.5-6-9.5-6Z" />
    <circle cx="12" cy="12" r="2.7" />
  </>,
  skills: <>
    <path d="m12 3 2.7 5.5 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.8 1-6.1-4.4-4.3 6.1-.9L12 3Z" />
  </>,
  memories: <>
    <path d="M3.5 5.5c3.2-1.4 6.1-.8 8.5 1.4 2.4-2.2 5.3-2.8 8.5-1.4v13c-3.2-1.4-6.1-.8-8.5 1.4-2.4-2.2-5.3-2.8-8.5-1.4v-13Z" />
    <path d="M12 6.9v13" />
  </>,
  voice: <>
    <rect x="9" y="2.5" width="6" height="12" rx="3" />
    <path d="M5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v3.5m-3.5 0h7" />
  </>,
  shortcuts: <>
    <rect x="2.8" y="5" width="18.4" height="14" rx="2" />
    <path d="M6.5 9h.01M10 9h.01M13.5 9h.01M17 9h.01M6.5 12.5h.01M10 12.5h.01M13.5 12.5h.01M17 12.5h.01M7 16h10" />
  </>,
  help: <>
    <circle cx="12" cy="12" r="9" />
    <path d="M9.6 9a2.5 2.5 0 1 1 4.2 1.8c-1 .9-1.8 1.1-1.8 2.7" />
    <path d="M12 17h.01" />
  </>
};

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

function SidebarIcon({ name }) {
  return <svg className="aone-settings-sidenav__icon" viewBox="0 0 24 24"
    fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round"
    strokeLinejoin="round" aria-hidden="true" focusable="false">
    {ICONS[name] || ICONS.help}
  </svg>;
}

// Desktop mounts the tabs inside the sidebar; Android keeps the same items in a horizontal row.
export default function SettingsSidebar({ fa, value, onSelect, inline }) {
  const [slot, setSlot] = useState(null);
  useEffect(() => { setSlot(document.getElementById("aone-side-conversations")); }, []);
  const renderTab = ([id, faLabel, enLabel]) => <button key={id} type="button"
    data-settings-section={id}
    aria-current={value === id ? "page" : undefined} onClick={() => onSelect(id)}>
    <SidebarIcon name={id} />
    <span>{fa ? faLabel : enLabel}</span>
  </button>;
  const nav = <div className={"aone-settings-sidenav" + (inline ? " is-inline" : "")} dir={fa ? "rtl" : "ltr"}
    role="navigation" aria-label={fa ? "بخش‌های تنظیمات" : "Settings sections"}>
    {inline && <header className="aone-settings-sidenav__header">
      <div className="aone-settings-sidenav__heading">
        <span className="aone-settings-sidenav__eyebrow">AVAN</span>
        <h1>{fa ? "تنظیمات" : "Settings"}</h1>
        <p>{fa ? "شخصی‌سازی و مدیریت همراهت" : "Personalize your companion"}</p>
      </div>
      <span className="aone-settings-sidenav__mark" aria-hidden="true"><SidebarIcon name="assistant" /></span>
    </header>}
    {inline ? <>
      <section className="aone-settings-sidenav__group" aria-label={fa ? "شخصی‌سازی" : "Personalization"}>
        {[TABS[0], TABS[5], TABS[6]].map(renderTab)}
      </section>
      <section className="aone-settings-sidenav__group" aria-label={fa ? "هوش مصنوعی و تعامل" : "AI and interaction"}>
        {[TABS[1], TABS[2], TABS[3]].map(renderTab)}
      </section>
      <section className="aone-settings-sidenav__group" aria-label={fa ? "ابزارها و پشتیبانی" : "Tools and support"}>
        {[TABS[4], TABS[8]].map(renderTab)}
      </section>
    </> : TABS.map(renderTab)}
  </div>;
  if (inline) return nav;
  return slot ? createPortal(nav, slot) : null;
}
