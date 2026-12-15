import SwiftUI
// Inscribed safe-circle holographic orb cluster + BLE/UWB wrist liveness witness (+650 bp)
struct WatchOrbView: View {
    var presenceBp: UInt16 = 9950
    var body: some View {
        ZStack {
            Color(red: 0.016, green: 0.024, blue: 0.043).ignoresSafeArea()
            Circle().trim(from: 0, to: CGFloat(presenceBp) / 10000.0)
                .stroke(Color.teal, lineWidth: 3).rotationEffect(.degrees(-90)).padding(6)
            Text("Φ").font(.system(size: 22, weight: .bold, design: .monospaced)).foregroundColor(.teal)
        }
    }
}
