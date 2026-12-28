import React, { useEffect, useState } from "react";
import { GlassSurface } from "../glass/GlassSurface.jsx";
import { MoodString } from "./MoodString.jsx";

const NAMES = {
  neutral: "معمولی", calm: "آرام", happy: "خوشحال", excited: "هیجان‌زده", playful: "بازیگوش", teasing: "شیطون",
  affectionate: "مهربون", grateful: "قدردان", hopeful: "امیدوار", content: "راضی", relieved: "آسوده",
  nostalgic: "دلتنگ", fearful: "نگران", sad: "غمگین", lonely: "تنها", guilty: "پشیمون", disappointed: "دلخور",
  angry: "عصبانی", frustrated: "کلافه", annoyed: "دمغ", jealous: "حسود", surprised: "متعجب", shy: "خجالتی",
  embarrassed: "خجالت‌زده", bored: "بی‌حوصله", curious: "کنجکاو", thinking: "تو فکر", confused: "گیج",
  proud: "مغرور", confident: "مطمئن", protective: "مراقب",
};

/** The companion's current emotion as a vibrating string. Re-read after each turn and every 30 s. */
export function MoodCard({ fa, call, characterId, busy }) {
  const [mood, setMood] = useState(null);
  useEffect(() => {
    if (!characterId || busy) return undefined;
    let live = true;
    const read = async () => {
      try {
        const next = await call("mood.current", { character_id: characterId }, characterId);
        if (live) setMood(next);
      } catch { /* keep the last known mood */ }
    };
    void read();
    const timer = window.setInterval(() => { if (!document.hidden) void read(); }, 30000);
    return () => { live = false; window.clearInterval(timer); };
  }, [call, characterId, busy]);
  const label = typeof mood?.label === "string" ? mood.label : "calm";
  return <GlassSurface className="aone-mood-card">
    <header><small>{fa ? "حال ای‌وان" : "AOne's mood"}</small><strong>{fa ? NAMES[label] || label : label}</strong></header>
    <MoodString emotion={label} level={typeof mood?.intensity === "number" ? mood.intensity : 0.3} />
  </GlassSurface>;
}
