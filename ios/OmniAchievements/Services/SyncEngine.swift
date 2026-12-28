import Foundation
import Network
import Combine

enum SyncState: Equatable {
    case synced
    case syncing
    case pending(Int)
    case offline
    case error(String)

    var label: String {
        switch self {
        case .synced: return "Synced"
        case .syncing: return "Syncing..."
        case .pending(let n): return "\(n) Queued"
        case .offline: return "Offline"
        case .error: return "Sync Error"
        }
    }
}

@MainActor
final class SyncEngine: ObservableObject {
    static let shared = SyncEngine()

    @Published var isOnline: Bool = true
    @Published var state: SyncState = .synced
    @Published var pendingCount: Int = 0
    @Published var lastSyncDate: Date? = nil

    private let monitor = NWPathMonitor()
    private let monitorQueue = DispatchQueue(label: "com.omniachievements.network")
    private var isRunningSync = false

    private init() {
        monitor.pathUpdateHandler = { [weak self] path in
            let online = path.status == .satisfied
            Task { @MainActor [weak self] in
                guard let self else { return }
                let wasOffline = !self.isOnline
                self.isOnline = online
                if !online {
                    self.state = .offline
                } else if wasOffline {
                    await self.syncNow()
                }
            }
        }
        monitor.start(queue: monitorQueue)
    }

    func refreshPendingCount() {
        guard let pid = APIClient.shared.profileId else { return }
        pendingCount = OfflineStore.shared.pendingCount(profileId: pid)
        if !isOnline {
            state = .offline
        } else if pendingCount > 0 {
            state = .pending(pendingCount)
        } else if !isRunningSync {
            state = .synced
        }
    }

    func enqueue(method: String, endpoint: String, jsonBody: [String: Any]?, description: String) {
        guard let pid = APIClient.shared.profileId else { return }
        let bodyData = jsonBody.flatMap { try? JSONSerialization.data(withJSONObject: $0) }
        let mut = QueuedMutation(
            id: UUID().uuidString,
            profileId: pid,
            method: method,
            endpoint: endpoint,
            bodyData: bodyData,
            createdAt: Date(),
            description: description
        )
        OfflineStore.shared.enqueueMutation(mut)
        refreshPendingCount()
    }

    @discardableResult
    func syncNow() async -> Bool {
        guard !isRunningSync,
              let pid = APIClient.shared.profileId,
              APIClient.shared.masterToken != nil else {
            return false
        }

        let health = await APIClient.shared.testConnection()
        guard health.online else {
            isOnline = false
            state = .offline
            return false
        }

        isOnline = true
        isRunningSync = true
        state = .syncing
        defer { isRunningSync = false }

        // 1. Replay queued offline mutations sequentially
        let queued = OfflineStore.shared.loadQueue(profileId: pid)
        for item in queued {
            do {
                _ = try await APIClient.shared.sendRaw(endpoint: item.endpoint, method: item.method, body: item.bodyData)
                OfflineStore.shared.removeMutation(profileId: pid, id: item.id)
            } catch let APIError.serverError(code, _) where code >= 400 && code < 500 {
                // Discard invalid 4xx mutation so it doesn't stall the queue
                OfflineStore.shared.removeMutation(profileId: pid, id: item.id)
            } catch {
                pendingCount = OfflineStore.shared.pendingCount(profileId: pid)
                state = .offline
                return false
            }
        }

        // 2. Pull fresh authoritative cloud snapshot
        do {
            let snap = try await APIClient.shared.pullSyncSnapshot()
            OfflineStore.shared.cacheGames(profileId: pid, games: snap.games)
            OfflineStore.shared.cachePlatforms(profileId: pid, platforms: snap.platforms)
            if let prof = snap.profile {
                var existing = OfflineStore.shared.loadProfiles()
                if let idx = existing.firstIndex(where: { $0.id == prof.id }) {
                    existing[idx] = prof
                } else {
                    existing.append(prof)
                }
                OfflineStore.shared.cacheProfiles(existing)
            }

            let grouped = Dictionary(grouping: snap.achievements, by: \.game_id)
            for (gid, list) in grouped {
                OfflineStore.shared.cacheAchievements(gameId: gid, achievements: list)
            }

            lastSyncDate = Date()
            pendingCount = OfflineStore.shared.pendingCount(profileId: pid)
            state = pendingCount > 0 ? .pending(pendingCount) : .synced
            return true
        } catch {
            pendingCount = OfflineStore.shared.pendingCount(profileId: pid)
            state = .error(error.localizedDescription)
            return false
        }
    }
}
