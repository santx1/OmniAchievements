import SwiftUI

struct SteamSyncSheet: View {
    @EnvironmentObject var appState: AppState
    @Environment(\.dismiss) var dismiss

    @State private var isSyncing = false
    @State private var statusMessage: String? = nil
    @State private var isError = false
    @State private var blacklist: [BlacklistItem] = []

    var body: some View {
        NavigationStack {
            List {
                Section("Steam Web API & Family Sharing") {
                    if let p = appState.activeProfile {
                        VStack(alignment: .leading, spacing: 4) {
                            Text("Profile: \(p.name)").font(.headline)
                            Text(p.steam_id?.isEmpty == false ? "SteamID64: \(p.steam_id!)" : "Set your SteamID64 in Settings > Steam & Family")
                                .font(.caption).foregroundStyle(.secondary)
                        }
                    }

                    Button {
                        Task { await syncNow() }
                    } label: {
                        HStack {
                            if isSyncing { ProgressView() }
                            Image(systemName: "arrow.triangle.2.circlepath")
                            Text(isSyncing ? "Synchronizing with Steam..." : "Start Steam Sync").bold()
                        }
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 6)
                    }
                    .buttonStyle(.borderedProminent)
                    .disabled(isSyncing)

                    if let msg = statusMessage {
                        Text(msg)
                            .font(.footnote.weight(.semibold))
                            .foregroundStyle(isError ? .red : .green)
                    }
                }

                Section("Steam Blacklist (\(blacklist.count))") {
                    if blacklist.isEmpty {
                        Text("No blacklisted games.").font(.caption).foregroundStyle(.secondary)
                    } else {
                        ForEach(blacklist) { item in
                            HStack {
                                VStack(alignment: .leading) {
                                    Text(item.title).font(.subheadline.bold())
                                    Text("AppID \(item.steam_app_id)").font(.caption2).foregroundStyle(.secondary)
                                }
                                Spacer()
                                Button("Restore") {
                                    Task {
                                        try? await APIClient.shared.removeBlacklist(appId: item.steam_app_id)
                                        await loadBlacklist()
                                    }
                                }.buttonStyle(.bordered).controlSize(.small)
                            }
                        }
                    }
                }
            }
            .navigationTitle("Sync Steam")
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button("Done") { dismiss() } } }
            .task { await loadBlacklist() }
        }
    }

    private func loadBlacklist() async {
        blacklist = (try? await APIClient.shared.listBlacklist()) ?? []
    }

    private func syncNow() async {
        isSyncing = true
        statusMessage = nil
        isError = false
        defer { isSyncing = false }

        do {
            let msg = try await APIClient.shared.syncSteam()
            statusMessage = msg
            await appState.refreshLibraryAndSync()
            appState.hapticSuccess()
        } catch {
            isError = true
            statusMessage = error.localizedDescription
        }
    }
}
