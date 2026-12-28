import SwiftUI

@main
struct OmniAchievementsApp: App {
    @StateObject private var appState = AppState()

    var body: some Scene {
        WindowGroup {
            ZStack {
                Group {
                    if appState.isLoading {
                        VStack(spacing: 16) {
                            ProgressView()
                                .scaleEffect(1.2)
                            Text("Loading OmniAchievements...")
                                .font(.footnote.weight(.semibold))
                                .foregroundStyle(.secondary)
                        }
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                    } else if !appState.isMasterAuthenticated {
                        MasterPasswordView()
                    } else if appState.activeProfile == nil {
                        ProfileSelectorView()
                    } else {
                        MainTabView()
                    }
                }
                .environmentObject(appState)
                .tint(appState.accentColor)
                .preferredColorScheme(appState.colorScheme)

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
                }
            }
            .task {
                await appState.bootstrap()
            }
        }
    }
}
