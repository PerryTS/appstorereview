import StoreKit

#if canImport(UIKit)
import UIKit
#endif

typealias ReviewCallback = @convention(c) (UnsafeMutableRawPointer, UnsafePointer<CChar>) -> Void

@_cdecl("swift_appreview_request")
func swiftRequestReview(
    _ callback: @escaping ReviewCallback,
    _ context: UnsafeMutableRawPointer
) {
    DispatchQueue.main.async {
        #if canImport(UIKit)
        if let windowScene = UIApplication.shared.connectedScenes
            .first(where: { $0.activationState == .foregroundActive }) as? UIWindowScene {
            SKStoreReviewController.requestReview(in: windowScene)
            let result = "{\"success\":true}"
            result.withCString { callback(context, $0) }
        } else {
            let error = "{\"error\":\"No active window scene found\"}"
            error.withCString { callback(context, $0) }
        }
        #elseif canImport(AppKit)
        SKStoreReviewController.requestReview()
        let result = "{\"success\":true}"
        result.withCString { callback(context, $0) }
        #else
        let error = "{\"error\":\"Platform not supported\"}"
        error.withCString { callback(context, $0) }
        #endif
    }
}
