import SwiftUI

@main
struct PrometheanApp: App {
    var body: some Scene {
        WindowGroup {
            GlassesHudPill(presenceBp: 9950)
        }
    }
}
