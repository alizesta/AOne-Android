export {};

declare global {
  interface Window {
    KiraAndroid?: {
      firebaseConfigured?: () => boolean;
      firebaseSignIn?: () => void;
      firebaseSignOut?: () => void;
      firebaseCurrentUser?: () => void;
    };
  }
}
