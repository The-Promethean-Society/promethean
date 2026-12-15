import SwiftUI
// Translucent waveguide HUD pill: zero heavy graphics, passive temple liveness (+500 bp)
struct GlassesHudPill: View {
    var presenceBp: UInt16 = 9950
    var body: some View {
        HStack(spacing: 12) {
            Text("● PROM LIVE • \(presenceBp) bp").foregroundColor(.cyan)
            Text("2,500 PROM | 1.0M UVT").foregroundColor(.white)
        }.font(.system(size: 12, weight: .semibold, design: .monospaced))
         .padding(.horizontal, 16).padding(.vertical, 8).background(Color.black.opacity(0.88)).clipShape(Capsule())
    }
}
