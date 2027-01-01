import SwiftUI

struct AccentPreset: Identifiable, Hashable {
    let id: String
    let name: String
    let hex: String

    static let all: [AccentPreset] = [
        AccentPreset(id: "indigo", name: "Indigo", hex: "#6366f1"),
        AccentPreset(id: "cyan", name: "Cyan", hex: "#06b6d4"),
        AccentPreset(id: "emerald", name: "Emerald", hex: "#10b981"),
        AccentPreset(id: "amber", name: "Amber", hex: "#f59e0b"),
        AccentPreset(id: "crimson", name: "Crimson", hex: "#ef4444"),
        AccentPreset(id: "violet", name: "Violet", hex: "#8b5cf6"),
        AccentPreset(id: "rose", name: "Rose", hex: "#f43f5e"),
    ]
}

struct AvatarPreset: Identifiable, Hashable {
    let id: String
    let name: String
    let bgHex: String
    let fgHex: String

    static let all: [AvatarPreset] = [
        AvatarPreset(id: "neutral-slate", name: "Slate", bgHex: "#cbd5e1", fgHex: "#475569"),
        AvatarPreset(id: "neutral-blue", name: "Ocean", bgHex: "#bfdbfe", fgHex: "#1d4ed8"),
        AvatarPreset(id: "neutral-sage", name: "Sage", bgHex: "#bbf7d0", fgHex: "#15803d"),
        AvatarPreset(id: "neutral-amber", name: "Amber", bgHex: "#fde68a", fgHex: "#b45309"),
        AvatarPreset(id: "neutral-gray", name: "Taupe", bgHex: "#e5e7eb", fgHex: "#374151"),
        AvatarPreset(id: "neutral-rose", name: "Rose", bgHex: "#fecdd3", fgHex: "#be123c"),
        AvatarPreset(id: "neutral-teal", name: "Teal", bgHex: "#99f6e4", fgHex: "#0f766e"),
        AvatarPreset(id: "neutral-violet", name: "Violet", bgHex: "#ddd6fe", fgHex: "#6d28d9"),
    ]
}

struct FamilyAccount: Codable, Identifiable, Hashable {
    var id: String { steamId }
    var name: String
    var steamId: String
}

struct Profile: Codable, Identifiable, Hashable {
    let id: String
    var name: String
    var avatar: String
    var theme: String
    var accent_color: String
    var language: String?
    var steam_id: String?
    var retro_username: String?
    var family_steam_ids: String?
    var created_at: String?
    var updated_at: String?

    var effectiveLang: String { (language == "es") ? "es" : "en" }
    var effectiveTheme: String {
        switch theme {
        case "light", "dark", "system": return theme
        default: return "system"
        }
    }
    var effectiveAccent: String { accent_color.isEmpty ? "#6366f1" : accent_color }

    var parsedFamilyAccounts: [FamilyAccount] {
        guard let raw = family_steam_ids, let data = raw.data(using: .utf8) else { return [] }
        return (try? JSONDecoder().decode([FamilyAccount].self, from: data)) ?? []
    }
}

struct Game: Codable, Identifiable, Hashable {
    let id: String
    var profile_id: String
    var title: String
    var platform: String
    var external_id: String?
    var cover_image: String?
    var banner_image: String?
    var hero_image: String?
    var icon_image: String?
    var status: String
    var is_custom: Int?
    var is_family_shared: Int?
    var family_owner: String?
    var playtime_minutes: Int
    var total_achievements: Int
    var unlocked_achievements: Int
    var user_rating: Double?
    var notes: String?
    var last_played_at: String?
    var created_at: String?
    var updated_at: String?

    var completionPercent: Int {
        guard total_achievements > 0 else { return 0 }
        return Int((Double(unlocked_achievements) / Double(total_achievements) * 100.0).rounded())
    }

    var playtimeHours: Double {
        (Double(playtime_minutes) / 60.0 * 10.0).rounded() / 10.0
    }

    var isCompleted100: Bool { status == "completed_100" }
    var isShared: Bool { (is_family_shared ?? 0) == 1 }
}

struct Achievement: Codable, Identifiable, Hashable {
    let id: String
    var game_id: String
    var profile_id: String
    var api_name: String
    var display_name: String
    var description: String?
    var display_name_es: String?
    var description_es: String?
    var icon_unlocked: String?
    var icon_locked: String?
    var is_unlocked: Int
    var unlocked_at: String?
    var progress_current: Double?
    var progress_max: Double?
    var created_at: String?
    var updated_at: String?

    var isUnlockedBool: Bool { is_unlocked == 1 }

    func localizedTitle(lang: String) -> String {
        if lang == "es", let es = display_name_es, !es.trimmingCharacters(in: .whitespaces).isEmpty {
            return es
        }
        return display_name
    }

    func localizedDescription(lang: String) -> String {
        if lang == "es", let es = description_es, !es.trimmingCharacters(in: .whitespaces).isEmpty {
            return es
        }
        return description ?? ""
    }
}

struct CustomPlatform: Codable, Identifiable, Hashable {
    let id: String
    var name: String
    var color: String
    var sort_order: Int?
}

struct BlacklistItem: Codable, Identifiable, Hashable {
    let id: String
    let steam_app_id: String
    let title: String
    let reason: String?
    let created_at: String?
}

struct StatsSummary: Codable {
    let totalGames: Int
    let unplayed: Int
    let playing: Int
    let finished: Int
    let completed100: Int
    let totalPlaytimeHours: Double
    let totalAvailableAchievements: Int
    let totalUnlockedAchievements: Int
    let completionPercentage: Int
}

struct PlatformStat: Codable, Identifiable {
    var id: String { platform }
    let platform: String
    let count: Int
}

struct HallOfFameGame: Codable, Identifiable {
    let id: String
    let title: String
    let platform: String
    let cover_image: String?
    let total_achievements: Int
    let unlocked_achievements: Int
    let playtime_minutes: Int
}

struct RecentAchievement: Codable, Identifiable {
    let id: String
    let display_name: String
    let display_name_es: String?
    let description: String?
    let icon_unlocked: String?
    let unlocked_at: String?
    let game_id: String
    let game_title: String
    let platform: String
    let cover_image: String?
}

struct StatsData: Codable {
    let summary: StatsSummary
    let platforms: [PlatformStat]
    let hallOfFame: [HallOfFameGame]
    let recentAchievements: [RecentAchievement]
}

struct SystemSettings: Codable {
    let hasSteamApiKey: Bool
    let steamApiKeyMasked: String
    let hasSteamGridDbApiKey: Bool
    let steamGridDbApiKeyMasked: String
    let hasGeminiApiKey: Bool
    let geminiApiKeyMasked: String
    let port: Int
    let isProduction: Bool
}

struct SteamGridDbGame: Codable, Identifiable {
    let id: Int
    let name: String
}

struct SteamGridItem: Codable, Identifiable {
    let id: Int
    let url: String
    let thumb: String?
}

struct RetroSearchResult: Codable, Identifiable {
    let id: Int
    let title: String
    let console: String?
    let icon: String?
}

struct GeneratedAchievement: Codable, Identifiable {
    var id: String { apiName }
    let apiName: String
    let displayName: String
    let description: String
    let displayName_es: String?
    let description_es: String?
    let tier: String
    let points: Int
    let category: String
    let iconSymbol: String
    let iconColor: String
    let secret: Bool
    let iconUnlocked: String?
    let iconLocked: String?
}

struct AchievementPack: Codable {
    let gameTitle: String
    let platform: String
    let totalAchievements: Int
    let totalPoints: Int
    let generatedBy: String
    let achievements: [GeneratedAchievement]
}

struct QueuedMutation: Codable, Identifiable {
    let id: String
    let profileId: String
    let method: String
    let endpoint: String
    let bodyData: Data?
    let createdAt: Date
    let description: String
}

struct SyncPullResponse: Codable {
    let timestamp: String
    let profile: Profile?
    let games: [Game]
    let achievements: [Achievement]
    let platforms: [CustomPlatform]
    let blacklist: [BlacklistItem]
}

extension Color {
    init(hex: String) {
        let clean = hex.trimmingCharacters(in: CharacterSet.alphanumerics.inverted)
        var int: UInt64 = 0
        Scanner(string: clean).scanHexInt64(&int)
        let r, g, b: UInt64
        switch clean.count {
        case 6:
            (r, g, b) = ((int >> 16) & 0xFF, (int >> 8) & 0xFF, int & 0xFF)
        default:
            (r, g, b) = (99, 102, 241)
        }
        self.init(.sRGB, red: Double(r) / 255, green: Double(g) / 255, blue: Double(b) / 255, opacity: 1)
    }
}
