import Foundation

/// Atomic local persistence layer for offline-first iOS / iPadOS experience.
final class OfflineStore {
    static let shared = OfflineStore()

    private let baseDir: URL
    private let encoder = JSONEncoder()
    private let decoder = JSONDecoder()

    private init() {
        let appSupport = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
            ?? FileManager.default.temporaryDirectory
        baseDir = appSupport.appendingPathComponent("OmniAchievementsCache", isDirectory: true)
        try? FileManager.default.createDirectory(at: baseDir, withIntermediateDirectories: true)
    }

    private func fileURL(_ name: String) -> URL {
        baseDir.appendingPathComponent("\(name).json")
    }

    private func save<T: Encodable>(_ value: T, name: String) {
        if let data = try? encoder.encode(value) {
            try? data.write(to: fileURL(name), options: .atomic)
        }
    }

    private func load<T: Decodable>(_ type: T.Type, name: String) -> T? {
        guard let data = try? Data(contentsOf: fileURL(name)) else { return nil }
        return try? decoder.decode(type, from: data)
    }

    // MARK: - Profiles
    func cacheProfiles(_ profiles: [Profile]) { save(profiles, name: "profiles") }
    func loadProfiles() -> [Profile] { load([Profile].self, name: "profiles") ?? [] }

    // MARK: - Games
    func cacheGames(profileId: String, games: [Game]) { save(games, name: "games_\(profileId)") }
    func loadGames(profileId: String) -> [Game] { load([Game].self, name: "games_\(profileId)") ?? [] }

    // MARK: - Achievements
    func cacheAchievements(gameId: String, achievements: [Achievement]) { save(achievements, name: "achs_\(gameId)") }
    func loadAchievements(gameId: String) -> [Achievement] { load([Achievement].self, name: "achs_\(gameId)") ?? [] }

    // MARK: - Platforms
    func cachePlatforms(profileId: String, platforms: [CustomPlatform]) { save(platforms, name: "platforms_\(profileId)") }
    func loadPlatforms(profileId: String) -> [CustomPlatform] { load([CustomPlatform].self, name: "platforms_\(profileId)") ?? [] }

    // MARK: - Stats
    func cacheStats(profileId: String, stats: StatsData) { save(stats, name: "stats_\(profileId)") }
    func loadStats(profileId: String) -> StatsData? { load(StatsData.self, name: "stats_\(profileId)") }

    // MARK: - Atomic Mutation Queue
    func loadQueue(profileId: String) -> [QueuedMutation] {
        load([QueuedMutation].self, name: "queue_\(profileId)") ?? []
    }

    func enqueueMutation(_ mutation: QueuedMutation) {
        var q = loadQueue(profileId: mutation.profileId)
        q.append(mutation)
        save(q, name: "queue_\(mutation.profileId)")
    }

    func removeMutation(profileId: String, id: String) {
        var q = loadQueue(profileId: profileId)
        q.removeAll { $0.id == id }
        save(q, name: "queue_\(profileId)")
    }

    func pendingCount(profileId: String) -> Int {
        loadQueue(profileId: profileId).count
    }

    // MARK: - Optimistic Local Helpers
    func optimisticToggleAchievement(profileId: String, gameId: String, achievementId: String, isUnlocked: Bool) {
        var achs = loadAchievements(gameId: gameId)
        let nowIso = ISO8601DateFormatter().string(from: Date())
        if let idx = achs.firstIndex(where: { $0.id == achievementId }) {
            achs[idx].is_unlocked = isUnlocked ? 1 : 0
            achs[idx].unlocked_at = isUnlocked ? nowIso : ""
            cacheAchievements(gameId: gameId, achievements: achs)
        }

        let total = achs.count
        let unlocked = achs.filter { $0.is_unlocked == 1 }.count
        var games = loadGames(profileId: profileId)
        if let gIdx = games.firstIndex(where: { $0.id == gameId }) {
            games[gIdx].total_achievements = total
            games[gIdx].unlocked_achievements = unlocked
            if total > 0 && unlocked == total {
                games[gIdx].status = "completed_100"
            } else if games[gIdx].status == "completed_100" && unlocked < total {
                games[gIdx].status = "playing"
            }
            cacheGames(profileId: profileId, games: games)
        }
    }

    func clearAll() {
        try? FileManager.default.removeItem(at: baseDir)
        try? FileManager.default.createDirectory(at: baseDir, withIntermediateDirectories: true)
    }
}
