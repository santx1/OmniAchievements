import Foundation

enum APIError: LocalizedError {
    case invalidURL
    case serverError(Int, String)
    case decodingError(String)
    case networkError(String)

    var errorDescription: String? {
        switch self {
        case .invalidURL: return "Invalid server URL. Configure it in Server Connection."
        case .serverError(_, let msg): return msg
        case .decodingError(let msg): return "Decode error: \(msg)"
        case .networkError(let msg): return msg
        }
    }
}

final class APIClient {
    static let shared = APIClient()

    private let defaults = UserDefaults.standard
    private let keyServerURL = "omni_ios_server_url"
    private let keyMasterToken = "omni_ios_master_token"
    private let keyProfileToken = "omni_ios_profile_token"
    private let keyProfileId = "omni_ios_profile_id"

    private let session: URLSession = {
        let cfg = URLSessionConfiguration.default
        cfg.timeoutIntervalForRequest = 15
        cfg.timeoutIntervalForResource = 60
        return URLSession(configuration: cfg)
    }()

    var serverURL: String {
        get { (defaults.string(forKey: keyServerURL) ?? "").trimmingCharacters(in: CharacterSet(charactersIn: "/ ")) }
        set { defaults.set(newValue.trimmingCharacters(in: CharacterSet(charactersIn: "/ ")), forKey: keyServerURL) }
    }

    var masterToken: String? {
        get { defaults.string(forKey: keyMasterToken) }
        set {
            if let v = newValue, !v.isEmpty { defaults.set(v, forKey: keyMasterToken) }
            else { defaults.removeObject(forKey: keyMasterToken) }
        }
    }

    var profileToken: String? {
        get { defaults.string(forKey: keyProfileToken) }
        set {
            if let v = newValue, !v.isEmpty { defaults.set(v, forKey: keyProfileToken) }
            else { defaults.removeObject(forKey: keyProfileToken) }
        }
    }

    var profileId: String? {
        get { defaults.string(forKey: keyProfileId) }
        set {
            if let v = newValue, !v.isEmpty { defaults.set(v, forKey: keyProfileId) }
            else { defaults.removeObject(forKey: keyProfileId) }
        }
    }

    private func buildRequest(endpoint: String, method: String, body: Data? = nil) throws -> URLRequest {
        guard !serverURL.isEmpty, let url = URL(string: "\(serverURL)/api\(endpoint)") else {
            throw APIError.invalidURL
        }
        var req = URLRequest(url: url)
        req.httpMethod = method
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        if let mt = masterToken {
            req.setValue("Bearer \(mt)", forHTTPHeaderField: "Authorization")
        }
        if let pt = profileToken {
            req.setValue(pt, forHTTPHeaderField: "X-Profile-Token")
        }
        if let pid = profileId {
            req.setValue(pid, forHTTPHeaderField: "X-Profile-Id")
        }
        req.httpBody = body
        return req
    }

    func sendRaw(endpoint: String, method: String, body: Data? = nil) async throws -> Data {
        let req = try buildRequest(endpoint: endpoint, method: method, body: body)
        do {
            let (data, response) = try await session.data(for: req)
            guard let http = response as? HTTPURLResponse else {
                throw APIError.networkError("Invalid HTTP response")
            }
            if !(200..<300).contains(http.statusCode) {
                if let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                   let msg = obj["error"] as? String {
                    throw APIError.serverError(http.statusCode, msg)
                }
                throw APIError.serverError(http.statusCode, "Server returned HTTP \(http.statusCode)")
            }
            return data
        } catch let e as APIError {
            throw e
        } catch {
            throw APIError.networkError(error.localizedDescription)
        }
    }

    func request<T: Decodable>(endpoint: String, method: String = "GET", jsonBody: [String: Any]? = nil) async throws -> T {
        let bodyData = try jsonBody.map { try JSONSerialization.data(withJSONObject: $0) }
        let data = try await sendRaw(endpoint: endpoint, method: method, body: bodyData)
        do {
            return try JSONDecoder().decode(T.self, from: data)
        } catch {
            throw APIError.decodingError(error.localizedDescription)
        }
    }

    func requestJSON(endpoint: String, method: String = "GET", jsonBody: [String: Any]? = nil) async throws -> [String: Any] {
        let bodyData = try jsonBody.map { try JSONSerialization.data(withJSONObject: $0) }
        let data = try await sendRaw(endpoint: endpoint, method: method, body: bodyData)
        return (try? JSONSerialization.jsonObject(with: data) as? [String: Any]) ?? [:]
    }

    // MARK: - Auth & Health
    func testConnection() async -> (online: Bool, latencyMs: Int, version: String?) {
        let start = Date()
        do {
            let json = try await requestJSON(endpoint: "/health")
            let ms = Int(Date().timeIntervalSince(start) * 1000)
            return (true, ms, json["version"] as? String)
        } catch {
            return (false, 0, nil)
        }
    }

    func checkAuthStatus() async -> Bool {
        guard let json = try? await requestJSON(endpoint: "/auth/status") else { return false }
        return (json["authenticated"] as? Bool) ?? false
    }

    func masterLogin(password: String) async throws -> String {
        let json = try await requestJSON(endpoint: "/auth/master-login", method: "POST", jsonBody: ["masterPassword": password])
        guard let token = json["token"] as? String else { throw APIError.serverError(401, "Missing token") }
        masterToken = token
        return token
    }

    func getSystemSettings() async throws -> SystemSettings {
        try await request(endpoint: "/auth/settings")
    }

    func updateSystemSettings(_ body: [String: Any]) async throws {
        _ = try await requestJSON(endpoint: "/auth/settings", method: "POST", jsonBody: body)
    }

    // MARK: - Profiles
    private struct ProfilesResp: Decodable { let profiles: [Profile] }
    private struct ProfileResp: Decodable { let profile: Profile }
    private struct VerifyPinResp: Decodable { let profileToken: String; let profile: Profile }

    func listProfiles() async throws -> [Profile] {
        let resp: ProfilesResp = try await request(endpoint: "/profiles")
        return resp.profiles
    }

    func createProfile(_ body: [String: Any]) async throws -> Profile {
        let resp: ProfileResp = try await request(endpoint: "/profiles", method: "POST", jsonBody: body)
        return resp.profile
    }

    func verifyPin(profileId: String, pin: String) async throws -> (String, Profile) {
        let resp: VerifyPinResp = try await request(endpoint: "/profiles/\(profileId)/verify-pin", method: "POST", jsonBody: ["pin": pin])
        return (resp.profileToken, resp.profile)
    }

    func updateProfile(id: String, body: [String: Any]) async throws -> Profile {
        let resp: ProfileResp = try await request(endpoint: "/profiles/\(id)", method: "PUT", jsonBody: body)
        return resp.profile
    }

    func deleteProfile(id: String) async throws {
        _ = try await requestJSON(endpoint: "/profiles/\(id)", method: "DELETE")
    }

    // MARK: - Platforms
    private struct PlatformsResp: Decodable { let platforms: [CustomPlatform] }
    private struct PlatformResp: Decodable { let platform: CustomPlatform }

    func listPlatforms() async throws -> [CustomPlatform] {
        let resp: PlatformsResp = try await request(endpoint: "/platforms")
        return resp.platforms
    }

    func createPlatform(name: String, color: String) async throws -> CustomPlatform {
        let resp: PlatformResp = try await request(endpoint: "/platforms", method: "POST", jsonBody: ["name": name, "color": color])
        return resp.platform
    }

    func deletePlatform(id: String) async throws {
        _ = try await requestJSON(endpoint: "/platforms/\(id)", method: "DELETE")
    }

    // MARK: - Games & Achievements
    private struct GamesResp: Decodable { let games: [Game] }
    private struct GameDetailResp: Decodable { let game: Game; let achievements: [Achievement] }
    private struct GameResp: Decodable { let game: Game }
    private struct AchResp: Decodable { let achievement: Achievement }
    private struct BlacklistResp: Decodable { let blacklist: [BlacklistItem] }

    func listGames() async throws -> [Game] {
        let resp: GamesResp = try await request(endpoint: "/games?sort=last_played")
        return resp.games
    }

    func getGameDetail(id: String) async throws -> (Game, [Achievement]) {
        let resp: GameDetailResp = try await request(endpoint: "/games/\(id)")
        return (resp.game, resp.achievements)
    }

    func createGame(_ body: [String: Any]) async throws -> Game {
        let resp: GameResp = try await request(endpoint: "/games", method: "POST", jsonBody: body)
        return resp.game
    }

    func updateGame(id: String, body: [String: Any]) async throws -> Game {
        let resp: GameResp = try await request(endpoint: "/games/\(id)", method: "PUT", jsonBody: body)
        return resp.game
    }

    func deleteGame(id: String, blacklist: Bool) async throws {
        _ = try await requestJSON(endpoint: "/games/\(id)", method: "DELETE", jsonBody: ["blacklist": blacklist])
    }

    func createAchievement(gameId: String, name: String, description: String) async throws -> Achievement {
        let resp: AchResp = try await request(
            endpoint: "/achievements/game/\(gameId)",
            method: "POST",
            jsonBody: ["display_name": name, "description": description]
        )
        return resp.achievement
    }

    func toggleAchievement(id: String, isUnlocked: Bool) async throws -> Achievement {
        let resp: AchResp = try await request(
            endpoint: "/achievements/\(id)/toggle",
            method: "PATCH",
            jsonBody: ["is_unlocked": isUnlocked]
        )
        return resp.achievement
    }

    func deleteAchievement(id: String) async throws {
        _ = try await requestJSON(endpoint: "/achievements/\(id)", method: "DELETE")
    }

    // MARK: - Sync, Stats, Integrations, Backups
    func pullSyncSnapshot() async throws -> SyncPullResponse {
        try await request(endpoint: "/sync/pull")
    }

    func getStats() async throws -> StatsData {
        try await request(endpoint: "/stats")
    }

    func syncSteam() async throws -> String {
        let json = try await requestJSON(endpoint: "/steam/sync", method: "POST", jsonBody: [:])
        return (json["message"] as? String) ?? "Steam sync completed!"
    }

    func resolveSteamVanity(_ vanity: String) async throws -> String {
        let json = try await requestJSON(endpoint: "/steam/resolve-vanity", method: "POST", jsonBody: ["vanityUrl": vanity])
        guard let sid = json["steamId"] as? String else { throw APIError.serverError(400, "Could not resolve SteamID") }
        return sid
    }

    func importSteamSchema(gameId: String, appId: String) async throws -> String {
        let json = try await requestJSON(endpoint: "/steam/import-to-game", method: "POST", jsonBody: ["gameId": gameId, "steamAppId": appId])
        return (json["message"] as? String) ?? "Imported Steam achievements!"
    }

    func listBlacklist() async throws -> [BlacklistItem] {
        let resp: BlacklistResp = try await request(endpoint: "/games/blacklist/list")
        return resp.blacklist
    }

    func removeBlacklist(appId: String) async throws {
        _ = try await requestJSON(endpoint: "/games/blacklist/\(appId)", method: "DELETE")
    }

    private struct SgdbSearchResp: Decodable { let results: [SteamGridDbGame] }
    private struct SgdbGridsResp: Decodable { let grids: [SteamGridItem] }
    private struct SgdbHeroesResp: Decodable { let heroes: [SteamGridItem] }

    func searchSteamGridDB(query: String) async throws -> [SteamGridDbGame] {
        let enc = query.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? query
        let resp: SgdbSearchResp = try await request(endpoint: "/steamgriddb/search?query=\(enc)")
        return resp.results
    }

    func getSteamGridDBGrids(gameId: Int) async throws -> [SteamGridItem] {
        let resp: SgdbGridsResp = try await request(endpoint: "/steamgriddb/grids/\(gameId)")
        return resp.grids
    }

    func getSteamGridDBHeroes(gameId: Int) async throws -> [SteamGridItem] {
        let resp: SgdbHeroesResp = try await request(endpoint: "/steamgriddb/heroes/\(gameId)")
        return resp.heroes
    }

    private struct RetroSearchResp: Decodable { let results: [RetroSearchResult] }

    func searchRetro(title: String) async throws -> [RetroSearchResult] {
        let enc = title.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? title
        let resp: RetroSearchResp = try await request(endpoint: "/retro/search?title=\(enc)")
        return resp.results
    }

    func syncRetro(gameId: String, retroGameId: String) async throws -> String {
        let json = try await requestJSON(endpoint: "/retro/sync", method: "POST", jsonBody: ["gameId": gameId, "retroGameId": retroGameId])
        return (json["message"] as? String) ?? "Synced RetroAchievements!"
    }

    private struct AiGenResp: Decodable { let pack: AchievementPack }

    func generateAiPack(gameTitle: String, platform: String, genre: String, count: Int, difficulty: String, style: String) async throws -> AchievementPack {
        let resp: AiGenResp = try await request(
            endpoint: "/ai/generate",
            method: "POST",
            jsonBody: [
                "gameTitle": gameTitle,
                "platform": platform,
                "genre": genre,
                "count": count,
                "difficulty": difficulty,
                "style": style,
            ]
        )
        return resp.pack
    }

    func applyAiPack(gameId: String, achievements: [GeneratedAchievement], replaceExisting: Bool) async throws {
        let achsData = try JSONEncoder().encode(achievements)
        let achsAny = (try JSONSerialization.jsonObject(with: achsData)) as? [[String: Any]] ?? []
        _ = try await requestJSON(
            endpoint: "/ai/apply",
            method: "POST",
            jsonBody: ["gameId": gameId, "achievements": achsAny, "replaceExisting": replaceExisting]
        )
    }

    func generateDeckyToken(profileId: String) async throws -> String {
        let json = try await requestJSON(endpoint: "/decky/pair", method: "POST", jsonBody: ["profileId": profileId])
        guard let tok = json["token"] as? String else { throw APIError.serverError(400, "Missing token") }
        return tok
    }

    func triggerBackupSnapshot() async throws -> String {
        let json = try await requestJSON(endpoint: "/backup/snapshot", method: "POST", jsonBody: [:])
        return (json["message"] as? String) ?? "Snapshot created"
    }

    func exportBackupJSON() async throws -> String {
        let data = try await sendRaw(endpoint: "/backup/export", method: "GET")
        return String(data: data, encoding: .utf8) ?? "{}"
    }
}
