import SwiftUI
import UIKit

struct TrophyUnlockNotification: Equatable {
    let id = UUID()
    let title: String
    let subtitle: String
    let iconURL: String?
    let isPlatinum100: Bool
}

@MainActor
final class AppState: ObservableObject {
    @Published var isLoading = true
    @Published var isMasterAuthenticated = false
    @Published var profiles: [Profile] = []
    @Published var activeProfile: Profile? = nil {
        didSet {
            if let p = activeProfile {
                themePreference = p.effectiveTheme
                accentHexPreference = p.effectiveAccent
                langPreference = p.effectiveLang
                applyWindowInterfaceStyle()
            }
        }
    }
    @Published var platforms: [CustomPlatform] = []
    @Published var games: [Game] = []
    @Published var toastMessage: String? = nil
    @Published var toastIsError = false
    @Published var trophyBanner: TrophyUnlockNotification? = nil
    @Published var showConfetti = false

    @Published var themePreference: String = UserDefaults.standard.string(forKey: "omni_ios_theme") ?? "system" {
        didSet {
            UserDefaults.standard.set(themePreference, forKey: "omni_ios_theme")
            applyWindowInterfaceStyle()
        }
    }
    @Published var accentHexPreference: String = UserDefaults.standard.string(forKey: "omni_ios_accent") ?? "#6366f1" {
        didSet {
            UserDefaults.standard.set(accentHexPreference, forKey: "omni_ios_accent")
        }
    }
    @Published var langPreference: String = UserDefaults.standard.string(forKey: "omni_ios_lang") ?? "en" {
        didSet {
            UserDefaults.standard.set(langPreference, forKey: "omni_ios_lang")
        }
    }

    let sync = SyncEngine.shared

    var colorScheme: ColorScheme? {
        switch themePreference {
        case "light": return .light
        case "dark": return .dark
        default: return nil // Sync with iOS System Appearance
        }
    }

    var accentColor: Color {
        Color(hex: accentHexPreference)
    }

    var lang: String {
        langPreference == "es" ? "es" : "en"
    }

    func t(_ en: String, es: String) -> String {
        lang == "es" ? es : en
    }

    func applyWindowInterfaceStyle() {
        let style: UIUserInterfaceStyle
        switch themePreference {
        case "light": style = .light
        case "dark": style = .dark
        default: style = .unspecified
        }
        for scene in UIApplication.shared.connectedScenes {
            if let windowScene = scene as? UIWindowScene {
                for window in windowScene.windows {
                    window.overrideUserInterfaceStyle = style
                }
            }
        }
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

    func triggerTrophyUnlock(title: String, gameTitle: String, iconURL: String?, reached100: Bool) {
        let banner = TrophyUnlockNotification(
            title: title,
            subtitle: reached100 ? t("100% Platinum Completed! • \(gameTitle)", es: "¡100% Platino Completado! • \(gameTitle)") : gameTitle,
            iconURL: iconURL,
            isPlatinum100: reached100
        )
        trophyBanner = banner
        if reached100 {
            hapticSuccess()
            showConfetti = true
            Task {
                try? await Task.sleep(nanoseconds: 2_800_000_000)
                showConfetti = false
            }
        } else {
            hapticImpact(.medium)
        }

        let currentId = banner.id
        Task {
            try? await Task.sleep(nanoseconds: 3_400_000_000)
            if trophyBanner?.id == currentId {
                trophyBanner = nil
            }
        }
    }

    func bootstrap() async {
        isLoading = true
        applyWindowInterfaceStyle()
        defer { isLoading = false }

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

        games = OfflineStore.shared.loadGames(profileId: profile.id)
        platforms = OfflineStore.shared.loadPlatforms(profileId: profile.id)
        await refreshLibraryAndSync()
    }

    func refreshLibraryAndSync() async {
        guard let pid = activeProfile?.id else { return }
        _ = await sync.syncNow()
        games = OfflineStore.shared.loadGames(profileId: pid)
        platforms = OfflineStore.shared.loadPlatforms(profileId: pid)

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
