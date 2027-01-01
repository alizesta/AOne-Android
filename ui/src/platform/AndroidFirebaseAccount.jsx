import React, { useEffect, useState } from "react";
import { GlassSurface } from "../glass/GlassSurface.jsx";
import "./android-firebase-auth.css";

export default function AndroidFirebaseAccount({ lang = "en" }) {
  const fa = lang === "fa";
  const [user, setUser] = useState(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [configured, setConfigured] = useState(null);

  useEffect(() => {
    const receive = event => {
      const detail = event?.detail ?? {};
      setBusy(false);
      if (detail.type === "signed_in") {
        setUser({
          uid: String(detail.uid || ""),
          email: String(detail.email || ""),
          displayName: String(detail.displayName || ""),
          photoUrl: String(detail.photoUrl || "")
        });
        setError("");
      } else if (detail.type === "signed_out") {
        setUser(null);
        setError("");
      } else if (detail.type === "error") {
        setError(String(detail.message || (fa ? "ورود با گوگل ناموفق بود." : "Google sign-in failed.")));
      }
    };
    window.addEventListener("aone-firebase-auth", receive);
    try {
      const bridge = window.KiraAndroid;
      setConfigured(typeof bridge?.firebaseConfigured === "function" && bridge.firebaseConfigured());
      bridge?.firebaseCurrentUser?.();
    } catch {
      setError(fa ? "پل ارتباطی اندروید در دسترس نیست." : "The Android account bridge is unavailable.");
    }
    return () => window.removeEventListener("aone-firebase-auth", receive);
  }, [fa]);

  const signIn = () => {
    setBusy(true);
    setError("");
    if (typeof window.KiraAndroid?.firebaseSignIn !== "function") {
      setBusy(false);
      setError(fa ? "ورود با گوگل در این نسخهٔ اندروید در دسترس نیست." : "Google sign-in is unavailable in this Android build.");
      return;
    }
    window.KiraAndroid.firebaseSignIn();
  };

  const signOut = () => {
    setBusy(true);
    setError("");
    if (typeof window.KiraAndroid?.firebaseSignOut !== "function") {
      setBusy(false);
      setError(fa ? "خروج از حساب در دسترس نیست." : "Sign-out is unavailable.");
      return;
    }
    window.KiraAndroid.firebaseSignOut();
  };

  return <GlassSurface className="aone-firebase-account" role="region"
    aria-label={fa ? "حساب گوگل آوان" : "Avan Google account"}>
    <div className="aone-firebase-account__copy">
      <strong>{fa ? "حساب آوان" : "Avan account"}</strong>
      <span>{user
        ? (user.displayName || user.email || (fa ? "حساب گوگل متصل است" : "Google account connected"))
        : (configured === false
          ? (fa ? "ورود با گوگل در این نسخه پیکربندی نشده است." : "Google sign-in is not configured in this build.")
          : (fa ? "برای اتصال حساب گوگل خودت وارد شو." : "Sign in with Google to connect your account."))}</span>
      {user?.email && user.displayName && <small>{user.email}</small>}
      {error && <span className="aone-firebase-account__error" role="alert">{error}</span>}
    </div>
    {user
      ? <button type="button" className="aone-firebase-account__button"
          disabled={busy} onClick={signOut}>
          {busy ? (fa ? "در حال انجام…" : "Working…") : (fa ? "خروج" : "Sign out")}
        </button>
      : <button type="button" className="aone-firebase-account__button"
          disabled={busy || configured === false} onClick={signIn}>
          {busy ? (fa ? "در حال اتصال…" : "Connecting…") : (fa ? "ورود با گوگل" : "Continue with Google")}
        </button>}
  </GlassSurface>;
}
