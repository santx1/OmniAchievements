import SwiftUI

/// Adaptive Console Showcase ambient background with soft accent glows for both Light & Dark modes.
struct AmbientShowcaseBackground: View {
    @EnvironmentObject var appState: AppState
    @Environment(\.colorScheme) var scheme

    var body: some View {
        ZStack {
            (scheme == .dark ? Color(hex: "#090d16") : Color(hex: "#f3f6fb"))
                .ignoresSafeArea()

            RadialGradient(
                colors: [
                    appState.accentColor.opacity(scheme == .dark ? 0.22 : 0.14),
                    .clear
                ],
                center: .topLeading,
                startRadius: 10,
                endRadius: 360
            )
            .ignoresSafeArea()

            RadialGradient(
                colors: [
                    Color.cyan.opacity(scheme == .dark ? 0.12 : 0.08),
                    .clear
                ],
                center: .topTrailing,
                startRadius: 20,
                endRadius: 320
            )
            .ignoresSafeArea()
        }
    }
}

/// Animated circular trophy completion gauge (PlayStation / Apple Arcade inspired).
struct CircularProgressRing: View {
    let progress: Double
    let isPlatinum: Bool
    let accent: Color
    var size: CGFloat = 58
    var lineWidth: CGFloat = 6

    private var clamped: Double { min(max(progress, 0), 1) }

    var body: some View {
        ZStack {
            Circle()
                .stroke(Color.primary.opacity(0.12), lineWidth: lineWidth)

            Circle()
                .trim(from: 0, to: clamped)
                .stroke(
                    AngularGradient(
                        colors: isPlatinum
                            ? [Color(hex: "#facc15"), Color(hex: "#f59e0b"), Color(hex: "#fde047"), Color(hex: "#facc15")]
                            : [accent, .cyan, accent],
                        center: .center
                    ),
                    style: StrokeStyle(lineWidth: lineWidth, lineCap: .round)
                )
                .rotationEffect(.degrees(-90))
                .animation(.spring(response: 0.6, dampingFraction: 0.8), value: clamped)

            VStack(spacing: 1) {
                if isPlatinum {
                    Image(systemName: "crown.fill")
                        .font(.system(size: size * 0.22, weight: .bold))
                        .foregroundStyle(Color(hex: "#eab308"))
                }
                Text("\(Int((clamped * 100).rounded()))%")
                    .font(.system(size: size * 0.23, weight: .heavy, design: .rounded))
                    .foregroundStyle(.primary)
            }
        }
        .frame(width: size, height: size)
    }
}

/// Compact top gaming profile showcase strip for the Library screen.
struct GamingSummaryBanner: View {
    @EnvironmentObject var appState: AppState
    @Environment(\.colorScheme) var scheme

    private var totalGames: Int { appState.games.count }
    private var completed100: Int { appState.games.filter { $0.isCompleted100 }.count }
    private var totalUnlocked: Int { appState.games.reduce(0) { $0 + $1.unlocked_achievements } }
    private var totalAvailable: Int { appState.games.reduce(0) { $0 + $1.total_achievements } }
    private var completionRatio: Double {
        guard totalAvailable > 0 else { return 0 }
        return Double(totalUnlocked) / Double(totalAvailable)
    }

    var body: some View {
        HStack(spacing: 14) {
            if let profile = appState.activeProfile {
                ProfileAvatarView(avatar: profile.avatar, accentHex: appState.accentHexPreference, size: 52)
                    .overlay(
                        RoundedRectangle(cornerRadius: 16, style: .continuous)
                            .stroke(
                                LinearGradient(colors: [appState.accentColor, .cyan], startPoint: .topLeading, endPoint: .bottomTrailing),
                                lineWidth: 2
                            )
                    )
                    .shadow(color: appState.accentColor.opacity(0.35), radius: 8, y: 3)
            }

            VStack(alignment: .leading, spacing: 5) {
                HStack(spacing: 6) {
                    Text(appState.activeProfile?.name ?? "Player")
                        .font(.headline.bold())
                        .lineLimit(1)
                    if completed100 > 0 {
                        Label("\(completed100)", systemImage: "crown.fill")
                            .font(.caption2.bold())
                            .padding(.horizontal, 7)
                            .padding(.vertical, 3)
                            .background(Color(hex: "#eab308").opacity(0.2), in: Capsule())
                            .foregroundStyle(Color(hex: "#d97706"))
                    }
                }

                HStack(spacing: 12) {
                    Label("\(totalGames) " + appState.t("games", es: "juegos"), systemImage: "gamecontroller.fill")
                    Label("\(totalUnlocked)/\(totalAvailable)", systemImage: "trophy.fill")
                }
                .font(.caption.weight(.medium))
                .foregroundStyle(.secondary)
            }

            Spacer(minLength: 4)

            CircularProgressRing(
                progress: completionRatio,
                isPlatinum: totalAvailable > 0 && totalUnlocked == totalAvailable,
                accent: appState.accentColor,
                size: 54,
                lineWidth: 5.5
            )
        }
        .padding(14)
        .background(
            RoundedRectangle(cornerRadius: 20, style: .continuous)
                .fill(scheme == .dark ? Color(hex: "#131b2e").opacity(0.88) : Color.white.opacity(0.92))
        )
        .overlay(
            RoundedRectangle(cornerRadius: 20, style: .continuous)
                .stroke(
                    LinearGradient(
                        colors: [appState.accentColor.opacity(0.4), Color.cyan.opacity(0.2), Color.primary.opacity(0.06)],
                        startPoint: .topLeading,
                        endPoint: .bottomTrailing
                    ),
                    lineWidth: 1.2
                )
        )
        .shadow(color: Color.black.opacity(scheme == .dark ? 0.35 : 0.08), radius: 14, y: 6)
    }
}

/// PlayStation / Steam-style sliding Trophy Unlocked notification banner.
struct TrophyUnlockBannerView: View {
    @EnvironmentObject var appState: AppState
    let notification: TrophyUnlockNotification

    var body: some View {
        HStack(spacing: 12) {
            ZStack {
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .fill(
                        LinearGradient(
                            colors: notification.isPlatinum100
                                ? [Color(hex: "#facc15"), Color(hex: "#ca8a04")]
                                : [appState.accentColor, .cyan],
                            startPoint: .topLeading,
                            endPoint: .bottomTrailing
                        )
                    )
                    .frame(width: 44, height: 44)
                    .shadow(color: (notification.isPlatinum100 ? Color.yellow : appState.accentColor).opacity(0.5), radius: 8)

                if let icon = notification.iconURL, icon.hasPrefix("http"), let url = URL(string: icon) {
                    AsyncImage(url: url) { img in
                        img.resizable().scaledToFill()
                    } placeholder: {
                        Image(systemName: notification.isPlatinum100 ? "crown.fill" : "trophy.fill")
                            .foregroundStyle(.white)
                    }
                    .frame(width: 38, height: 38)
                    .clipShape(RoundedRectangle(cornerRadius: 9, style: .continuous))
                } else {
                    Image(systemName: notification.isPlatinum100 ? "crown.fill" : "trophy.fill")
                        .font(.title3.bold())
                        .foregroundStyle(.white)
                }
            }

            VStack(alignment: .leading, spacing: 2) {
                Text(notification.isPlatinum100
                     ? appState.t("PLATINUM 100% UNLOCKED!", es: "¡PLATINO 100% DESBLOQUEADO!")
                     : appState.t("TROPHY UNLOCKED", es: "LOGRO DESBLOQUEADO"))
                    .font(.caption2.weight(.black))
                    .tracking(0.8)
                    .foregroundStyle(notification.isPlatinum100 ? Color(hex: "#facc15") : appState.accentColor)

                Text(notification.title)
                    .font(.subheadline.bold())
                    .lineLimit(1)

                Text(notification.subtitle)
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
            }

            Spacer(minLength: 0)
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 10)
        .background(.ultraThinMaterial, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
        .overlay(
            RoundedRectangle(cornerRadius: 18, style: .continuous)
                .stroke(
                    LinearGradient(
                        colors: notification.isPlatinum100
                            ? [Color(hex: "#fde047"), Color(hex: "#ca8a04")]
                            : [appState.accentColor.opacity(0.8), Color.cyan.opacity(0.5)],
                        startPoint: .topLeading,
                        endPoint: .bottomTrailing
                    ),
                    lineWidth: 1.5
                )
        )
        .shadow(color: Color.black.opacity(0.32), radius: 18, y: 8)
        .padding(.horizontal, 16)
    }
}

/// Pure SwiftUI celebratory particle confetti burst when completing a game to 100%.
struct ConfettiBurstView: View {
    @State private var animate = false

    private let colors: [Color] = [
        Color(hex: "#facc15"), Color(hex: "#6366f1"), Color(hex: "#06b6d4"),
        Color(hex: "#10b981"), Color(hex: "#f43f5e"), Color(hex: "#a855f7")
    ]

    var body: some View {
        GeometryReader { geo in
            ZStack {
                ForEach(0..<36, id: \.self) { idx in
                    let angle = Double(idx) * (360.0 / 36.0) * .pi / 180.0
                    let spread = CGFloat(90 + (idx % 5) * 42)
                    let dx = CGFloat(cos(angle)) * spread
                    let dy = CGFloat(sin(angle)) * spread + (animate ? CGFloat(260) : CGFloat(0))

                    RoundedRectangle(cornerRadius: 2)
                        .fill(colors[idx % colors.count])
                        .frame(width: idx % 2 == 0 ? 8 : 6, height: idx % 2 == 0 ? 14 : 6)
                        .rotationEffect(.degrees(animate ? Double(idx * 55) : 0))
                        .position(
                            x: geo.size.width / 2 + (animate ? dx : 0),
                            y: geo.size.height * 0.25 + (animate ? dy : 0)
                        )
                        .opacity(animate ? 0 : 1)
                        .animation(
                            .easeOut(duration: 1.8 + Double(idx % 4) * 0.22),
                            value: animate
                        )
                }
            }
        }
        .allowsHitTesting(false)
        .ignoresSafeArea()
        .onAppear {
            animate = true
        }
    }
}
