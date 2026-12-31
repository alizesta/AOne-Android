export {};

declare global {
  interface Window {
    KiraAndroid?: {
      firebaseSignIn?: () => void;
      firebaseSignOut?: () => void;
      firebaseCurrentUser?: () => void;
    };
  }
}
