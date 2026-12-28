import SwiftUI

struct AddGameSheet: View {
    @EnvironmentObject var appState: AppState
    @Environment(\.dismiss) var dismiss

    @State private var title = ""
    @State private var platform = "playstation"
    @State private var status = "unplayed"
    @State private var playtimeMinutes = "0"
    @State private var coverURL = ""
    @State private var heroURL = ""
    @State private var steamAppId = ""
    @State private var sgdbResults: [SteamGridDbGame] = []
    @State private var isSearchingArt = false
    @State private var isSaving = false

    var body: some View {
        NavigationStack {
            Form {
                Section("Game Details") {
                    HStack {
                        TextField("Game Title", text: $title)
                        Button(isSearchingArt ? "..." : "Find Art") {
                            Task { await searchArt() }
                        }
                        .disabled(isSearchingArt || title.trimmingCharacters(in: .whitespaces).isEmpty)
                    }

                    if !sgdbResults.isEmpty {
                        ScrollView(.horizontal, showsIndicators: false) {
                            HStack {
                                ForEach(sgdbResults) { item in
                                    Button(item.name) {
                                        Task { await pickArt(item) }
                                    }
                                    .buttonStyle(.bordered)
                                    .font(.caption)
                                }
                            }
                        }
                    }

                    Picker("Platform", selection: $platform) {
                        ForEach(appState.platforms) { p in
                            Text(p.name).tag(p.id)
                        }
                    }

                    Picker("Status", selection: $status) {
                        Text("Backlog (Unplayed)").tag("unplayed")
                        Text("Playing").tag("playing")
                        Text("Finished").tag("finished")
                        Text("100% Completed").tag("completed_100")
                    }

                    TextField("Playtime (minutes)", text: $playtimeMinutes)
                        .keyboardType(.numberPad)
                }

                Section("Artwork & Steam Schema (Optional)") {
                    TextField("Cover URL (600x900)", text: $coverURL)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    TextField("Hero Banner URL (1920x620)", text: $heroURL)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    TextField("Steam AppID (Auto-imports achievements)", text: $steamAppId)
                        .keyboardType(.numberPad)
                }
            }
            .navigationTitle("Add Game")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(isSaving ? "Adding..." : "Add") {
                        Task { await addGame() }
                    }
                    .disabled(isSaving || title.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            }
        }
    }

    private func searchArt() async {
        isSearchingArt = true
        defer { isSearchingArt = false }
        if let res = try? await APIClient.shared.searchSteamGridDB(query: title) {
            sgdbResults = Array(res.prefix(6))
        }
    }

    private func pickArt(_ game: SteamGridDbGame) async {
        sgdbResults = []
        if let grids = try? await APIClient.shared.getSteamGridDBGrids(gameId: game.id), let first = grids.first {
            coverURL = first.url
        }
        if let heroes = try? await APIClient.shared.getSteamGridDBHeroes(gameId: game.id), let first = heroes.first {
            heroURL = first.url
        }
        appState.showToast("Artwork attached!")
    }

    private func addGame() async {
        isSaving = true
        defer { isSaving = false }

        let body: [String: Any] = [
            "title": title.trimmingCharacters(in: .whitespaces),
            "platform": platform,
            "status": status,
            "playtime_minutes": Int(playtimeMinutes) ?? 0,
            "cover_image": coverURL.trimmingCharacters(in: .whitespaces),
            "hero_image": heroURL.trimmingCharacters(in: .whitespaces),
            "external_id": steamAppId.trimmingCharacters(in: .whitespaces),
        ]

        do {
            let created = try await APIClient.shared.createGame(body)
            let appIdClean = steamAppId.trimmingCharacters(in: .whitespaces)
            if !appIdClean.isEmpty {
                _ = try? await APIClient.shared.importSteamSchema(gameId: created.id, appId: appIdClean)
            }
            await appState.refreshLibraryAndSync()
            appState.hapticSuccess()
            appState.showToast("Game added!")
            dismiss()
        } catch {
            // Queue offline if disconnected
            appState.sync.enqueue(method: "POST", endpoint: "/games", jsonBody: body, description: "Add \(title)")
            appState.showToast("Queued offline — will sync when online")
            dismiss()
        }
    }
}
