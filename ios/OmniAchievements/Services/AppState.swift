import SwiftUI
import UIKit

@MainActor
final class AppState: ObservableObject {
    @Published var isLoading = true
    @Published var isMasterAuthenticated = false
    @Published var profiles: [Profile] = []
    @Published var activeProfile: Profile? = nil
    @Published var platforms: [CustomPlatform] = []
    @Published var games: [Game] = []
    @Published var toastMessage: String? = nil
    @Published var toastIsError = false

    let sync = SyncEngine.shared

    var colorScheme: ColorScheme {
        activeProfile?.effectiveTheme == "light" ? .light : .dark
    }

    var accentColor: Color {
        Color(hex: activeProfile?.effectiveAccent ?? "#6366f1")
    }

    var lang: String {
        activeProfile?.effectiveLang ?? "en"
    }

    func t(_ en: String, es: String) -> String {
        lang == "es" ? es : en
    }

    func hapticImpact(_ style: UIImpactFeedbackGenerator.FeedbackStyle = .light) {
        UIImpactFeedbackGenerator(style: style).impactOccurred()
    }

    func hapticSuccess() {
        UINotificationFeedbackGenerator().notificationOccurred(.success)
    }

    func showToast(_ message: String, isError: Bool = false) {
        toastMessage = message
        toastIsError = isError
        Task {
            try? await Task.sleep(nanoseconds: 3_000_000_000)
            if toastMessage == message {
                toastMessage = nil
            }
        }
    }

    func bootstrap() async {
        isLoading = true
        defer { isLoading = false }

        // Restore offline cache immediately if tokens exist
        if APIClient.shared.masterToken != nil {
            let cachedProfiles = OfflineStore.shared.loadProfiles()
            if !cachedProfiles.isEmpty {
                profiles = cachedProfiles
                isMasterAuthenticated = true
                if let savedPid = APIClient.shared.profileId,
                   let found = cachedProfiles.first(where: { $0.id == savedPid }) {
                    activeProfile = found
                    games = OfflineStore.shared.loadGames(profileId: savedPid)
                    platforms = OfflineStore.shared.loadPlatforms(profileId: savedPid)
                    sync.refreshPendingCount()
                }
            }

            // Validate against live server if reachable
            let health = await APIClient.shared.testConnection()
            if health.online {
                let valid = await APIClient.shared.checkAuthStatus()
                isMasterAuthenticated = valid
                if valid {
                    await refreshProfiles()
                    if let pid = APIClient.shared.profileId,
                       let found = profiles.first(where: { $0.id == pid }) {
                        activeProfile = found
                        await refreshLibraryAndSync()
                    }
                }
            }
        }
    }

    func refreshProfiles() async {
        do {
            let list = try await APIClient.shared.listProfiles()
            profiles = list
            OfflineStore.shared.cacheProfiles(list)
        } catch {
            let cached = OfflineStore.shared.loadProfiles()
            if !cached.isEmpty { profiles = cached }
        }
    }

    func activateProfile(_ profile: Profile, token: String) async {
        APIClient.shared.profileId = profile.id
        APIClient.shared.profileToken = token
        activeProfile = profile
        hapticSuccess()

        // Load cached immediately, then sync cloud
        games = OfflineStore.shared.loadGames(profileId: profile.id)
        platforms = OfflineStore.shared.loadPlatforms(profileId: profile.id)
        await refreshLibraryAndSync()
    }

    func refreshLibraryAndSync() async {
        guard let pid = activeProfile?.id else { return }
        _ = await sync.syncNow()
        games = OfflineStore.shared.loadGames(profileId: pid)
        platforms = OfflineStore.shared.loadPlatforms(profileId: pid)

        // Fallback direct fetch if platforms empty
        if platforms.isEmpty, let livePlats = try? await APIClient.shared.listPlatforms() {
            platforms = livePlats
            OfflineStore.shared.cachePlatforms(profileId: pid, platforms: livePlats)
        }
    }

    func switchProfile() {
        APIClient.shared.profileId = nil
        APIClient.shared.profileToken = nil
        activeProfile = nil
        games = []
    }

    func lockServer() {
        APIClient.shared.masterToken = nil
        switchProfile()
        isMasterAuthenticated = false
    }
}
