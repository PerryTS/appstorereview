declare function sb_appreview_request(): number;

/**
 * Opens the native app store review prompt.
 *
 * - iOS: Uses SKStoreReviewController (Apple may throttle display).
 * - Android: Uses the Google Play In-App Review API (requires
 *   `com.google.android.play:review` in your Gradle dependencies).
 * - Other platforms: Resolves immediately with an error.
 */
export async function requestReview(): Promise<void> {
  await (sb_appreview_request() as any);
}
