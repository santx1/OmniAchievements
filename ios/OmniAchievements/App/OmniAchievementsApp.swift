import SwiftUI

@main
struct OmniAchievementsApp: App {
    @StateObject private var appState = AppState()

    var body: some Scene {
        WindowGroup {
            ZStack {
                Group {
                    if appState.isLoading {
                        ZStack {
                            AmbientShowcaseBackground()
                            VStack(spacing: 16) {
                                ZStack {
                                    RoundedRectangle(cornerRadius: 22, style: .continuous)
                                        .fill(LinearGradient(colors: [appState.accentColor, .cyan], startPoint: .topLeading, endPoint: .bottomTrailing))
                                        .frame(width: 68, height: 68)
                                        .shadow(color: appState.accentColor.opacity(0.45), radius: 18, y: 6)
                                    Image(systemName: "trophy.fill")
                                        .font(.system(size: 30, weight: .bold))
                                        .foregroundStyle(.white)
                                }
                                ProgressView()
                                    .scaleEffect(1.1)
                                Text(appState.t("Loading OmniAchievements...", es: "Cargando OmniAchievements..."))
                                    .font(.footnote.weight(.semibold))
                                    .foregroundStyle(.secondary)
                            }
                        }
                    } else if !appState.isMasterAuthenticated {
                        MasterPasswordView()
                    } else if appState.activeProfile == nil {
                        ProfileSelectorView()
                    } else {
                        MainTabView()
                    }
                }

                // Celebratory 100% Confetti overlay
                if appState.showConfetti {
                    ConfettiBurstView()
                        .zIndex(95)
                }

                // PlayStation / Steam-style sliding Trophy Unlocked banner
                if let banner = appState.trophyBanner {
                    VStack {
                        TrophyUnlockBannerView(notification: banner)
                            .padding(.top, 8)
                        Spacer()
                    }
                    .transition(.move(edge: .top).combined(with: .opacity))
                    .animation(.spring(response: 0.45, dampingFraction: 0.78), value: appState.trophyBanner)
                    .zIndex(90)
                }

                // Bottom toast notifications
                if let msg = appState.toastMessage {
                    VStack {
                        Spacer()
                        HStack(spacing: 8) {
                            Image(systemName: appState.toastIsError ? "exclamationmark.triangle.fill" : "checkmark.circle.fill")
                                .foregroundStyle(appState.toastIsError ? .red : appState.accentColor)
                            Text(msg)
                                .font(.subheadline.weight(.semibold))
                        }
                        .padding(.horizontal, 16)
                        .padding(.vertical, 12)
                        .background(.ultraThinMaterial, in: Capsule())
                        .overlay(Capsule().stroke(appState.toastIsError ? Color.red.opacity(0.5) : appState.accentColor.opacity(0.5), lineWidth: 1))
                        .shadow(radius: 12)
                        .padding(.bottom, 24)
                    }
                    .transition(.move(edge: .bottom).combined(with: .opacity))
                    .animation(.spring(), value: appState.toastMessage)
                    .zIndex(85)
                }
            }
            .environmentObject(appState)
            .tint(appState.accentColor)
            .preferredColorScheme(appState.colorScheme)
            .onChange(of: appState.themePreference) { _ in
                appState.applyWindowInterfaceStyle()
            }
            .task {
                await appState.bootstrap()
            }
        }
    }
}
