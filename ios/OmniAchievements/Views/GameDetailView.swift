import SwiftUI

struct GameDetailView: View {
    @EnvironmentObject var appState: AppState
    @Environment(\.dismiss) var dismiss

    @State var game: Game
    @State private var achievements: [Achievement] = []
    @State private var selectedTab = 0
    @State private var achFilter = "all"

    // Sheets
    @State private var showAiSheet = false
    @State private var showAddAch = false
    @State private var showSteamImport = false
    @State private var showRetroSheet = false

    // Add custom achievement
    @State private var newAchName = ""
    @State private var newAchDesc = ""

    // Steam import
    @State private var importAppId = ""

    // RetroAchievements
    @State private var raQuery = ""
    @State private var raGameId = ""
    @State private var raResults: [RetroSearchResult] = []

    // Overview editing
    @State private var editTitle = ""
    @State private var editPlatform = ""
    @State private var editStatus = "unplayed"
    @State private var editPlaytime = "0"
    @State private var editRating: Double = 0
    @State private var editNotes = ""
    @State private var editCover = ""
    @State private var editHero = ""

    // SteamGridDB Artwork
    @State private var artQuery = ""
    @State private var artGames: [SteamGridDbGame] = []
    @State private var artGrids: [SteamGridItem] = []
    @State private var artHeroes: [SteamGridItem] = []

    private var filteredAchievements: [Achievement] {
        switch achFilter {
        case "unlocked": return achievements.filter { $0.isUnlockedBool }
        case "locked": return achievements.filter { !$0.isUnlockedBool }
        default: return achievements
        }
    }

    var body: some View {
        ScrollView {
            VStack(spacing: 16) {
                heroHeader

                Picker("Section", selection: $selectedTab) {
                    Text(appState.t("Achievements", es: "Logros")).tag(0)
                    Text(appState.t("Overview", es: "Resumen")).tag(1)
                    Text(appState.t("Artwork", es: "Portadas")).tag(2)
                }
                .pickerStyle(.segmented)
                .padding(.horizontal)

                if selectedTab == 0 {
                    achievementsSection
                } else if selectedTab == 1 {
                    overviewSection
                } else {
                    artworkSection
                }
            }
            .padding(.bottom, 32)
        }
        .navigationTitle(game.title)
        .navigationBarTitleDisplayMode(.inline)
        .task {
            hydrateForm(from: game)
            await loadDetail()
        }
        .sheet(isPresented: $showAiSheet) {
            AiArchitectSheet(game: game) {
                Task { await loadDetail(); await appState.refreshLibraryAndSync() }
            }
        }
        .sheet(isPresented: $showAddAch) { addAchSheet }
        .sheet(isPresented: $showSteamImport) { steamImportSheet }
        .sheet(isPresented: $showRetroSheet) { retroSheet }
    }

    private var heroHeader: some View {
        ZStack(alignment: .bottomLeading) {
            if let hero = (game.hero_image?.isEmpty == false ? game.hero_image : game.banner_image),
               let url = URL(string: hero) {
                AsyncImage(url: url) { image in
                    image.resizable().scaledToFill()
                } placeholder: {
                    Color(.systemGray5)
                }
                .frame(height: 190)
                .clipped()
            } else {
                LinearGradient(colors: [appState.accentColor.opacity(0.4), Color(.systemBackground)], startPoint: .top, endPoint: .bottom)
                    .frame(height: 170)
            }

            LinearGradient(colors: [.clear, Color.black.opacity(0.85)], startPoint: .top, endPoint: .bottom)

            HStack(alignment: .bottom, spacing: 12) {
                if let cov = game.cover_image, let url = URL(string: cov) {
                    AsyncImage(url: url) { image in
                        image.resizable().scaledToFill()
                    } placeholder: { Color.gray.opacity(0.3) }
                    .frame(width: 68, height: 102)
                    .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
                    .overlay(RoundedRectangle(cornerRadius: 10).stroke(Color.white.opacity(0.25), lineWidth: 1))
                }

                VStack(alignment: .leading, spacing: 6) {
                    HStack(spacing: 6) {
                        Text(game.platform.uppercased())
                            .font(.caption2.bold())
                            .padding(.horizontal, 8).padding(.vertical, 3)
                            .background(.ultraThinMaterial, in: Capsule())
                        if game.isCompleted100 {
                            Label("100%", systemImage: "crown.fill")
                                .font(.caption2.bold())
                                .padding(.horizontal, 8).padding(.vertical, 3)
                                .background(Color.yellow, in: Capsule())
                                .foregroundStyle(.black)
                        }
                    }
                    Text(game.title)
                        .font(.title3.bold())
                        .foregroundStyle(.white)
                        .lineLimit(2)

                    HStack(spacing: 10) {
                        ProgressView(value: Double(game.unlocked_achievements), total: Double(max(1, game.total_achievements)))
                            .tint(game.isCompleted100 ? .yellow : appState.accentColor)
                            .frame(maxWidth: 160)
                        Text("\(game.unlocked_achievements)/\(game.total_achievements) (\(game.completionPercent)%)")
                            .font(.caption.bold())
                            .foregroundStyle(.white.opacity(0.9))
                    }
                }
            }
            .padding()
        }
    }

    private var achievementsSection: some View {
        VStack(alignment: .leading, spacing: 12) {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) {
                    Button { showAiSheet = true } label: {
                        Label("AI Architect", systemImage: "sparkles")
                    }.buttonStyle(.borderedProminent).controlSize(.small)

                    Button { showAddAch = true } label: {
                        Label("Add", systemImage: "plus")
                    }.buttonStyle(.bordered).controlSize(.small)

                    Button { showSteamImport = true } label: {
                        Label("Steam Schema", systemImage: "square.and.arrow.down")
                    }.buttonStyle(.bordered).controlSize(.small)

                    Button { showRetroSheet = true } label: {
                        Label("RetroAchievements", systemImage: "dpad.fill")
                    }.buttonStyle(.bordered).controlSize(.small)
                }
                .padding(.horizontal)
            }

            HStack(spacing: 8) {
                ForEach([("all", "All (\(achievements.count))"), ("unlocked", "Unlocked"), ("locked", "Locked")], id: \.0) { item in
                    Button(item.1) { achFilter = item.0 }
                        .font(.caption.weight(.semibold))
                        .padding(.horizontal, 12).padding(.vertical, 6)
                        .background(achFilter == item.0 ? appState.accentColor : Color(.secondarySystemBackground), in: Capsule())
                        .foregroundStyle(achFilter == item.0 ? .white : .primary)
                }
            }
            .padding(.horizontal)

            if filteredAchievements.isEmpty {
                VStack(spacing: 8) {
                    Image(systemName: "trophy").font(.largeTitle).foregroundStyle(.secondary)
                    Text("No achievements yet").font(.headline)
                    Text("Tap AI Architect, Steam Schema, RetroAchievements, or Add.")
                        .font(.caption).foregroundStyle(.secondary).multilineTextAlignment(.center)
                }
                .frame(maxWidth: .infinity)
                .padding(32)
            } else {
                LazyVStack(spacing: 10) {
                    ForEach(filteredAchievements) { ach in
                        HStack(spacing: 12) {
                            achievementIcon(ach)

                            VStack(alignment: .leading, spacing: 3) {
                                Text(ach.localizedTitle(lang: appState.lang))
                                    .font(.subheadline.bold())
                                let desc = ach.localizedDescription(lang: appState.lang)
                                if !desc.isEmpty {
                                    Text(desc)
                                        .font(.caption)
                                        .foregroundStyle(.secondary)
                                        .lineLimit(3)
                                }
                            }

                            Spacer()

                            Button {
                                Task { await toggleAchievement(ach) }
                            } label: {
                                Image(systemName: ach.isUnlockedBool ? "checkmark.circle.fill" : "circle")
                                    .font(.title2)
                                    .foregroundStyle(ach.isUnlockedBool ? Color.yellow : .secondary)
                            }
                            .buttonStyle(.plain)
                        }
                        .padding(12)
                        .background(
                            (ach.isUnlockedBool ? appState.accentColor.opacity(0.10) : Color(.secondarySystemBackground)),
                            in: RoundedRectangle(cornerRadius: 14, style: .continuous)
                        )
                        .contextMenu {
                            Button(role: .destructive) {
                                Task { await deleteAchievement(ach) }
                            } label: {
                                Label("Delete Achievement", systemImage: "trash")
                            }
                        }
                    }
                }
                .padding(.horizontal)
            }
        }
    }

    @ViewBuilder
    private func achievementIcon(_ ach: Achievement) -> some View {
        let iconStr = ach.isUnlockedBool ? (ach.icon_unlocked ?? ach.icon_locked ?? "") : (ach.icon_locked ?? ach.icon_unlocked ?? "")
        if iconStr.hasPrefix("http"), let url = URL(string: iconStr) {
            AsyncImage(url: url) { image in
                image.resizable().scaledToFill()
            } placeholder: {
                trophyPlaceholder(unlocked: ach.isUnlockedBool)
            }
            .frame(width: 48, height: 48)
            .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
            .opacity(ach.isUnlockedBool ? 1.0 : 0.45)
        } else {
            trophyPlaceholder(unlocked: ach.isUnlockedBool)
        }
    }

    private func trophyPlaceholder(unlocked: Bool) -> some View {
        ZStack {
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(unlocked ? appState.accentColor.opacity(0.22) : Color(.tertiarySystemBackground))
            Image(systemName: unlocked ? "trophy.fill" : "lock.fill")
                .foregroundStyle(unlocked ? Color.yellow : .secondary)
        }
        .frame(width: 48, height: 48)
    }

    private var overviewSection: some View {
        VStack(spacing: 14) {
            VStack(alignment: .leading, spacing: 12) {
                TextField("Title", text: $editTitle)
                    .padding(10).background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 10))

                Picker("Platform", selection: $editPlatform) {
                    ForEach(appState.platforms) { p in Text(p.name).tag(p.id) }
                }
                .pickerStyle(.menu)

                Picker("Status", selection: $editStatus) {
                    Text("Backlog (Unplayed)").tag("unplayed")
                    Text("Playing").tag("playing")
                    Text("Finished").tag("finished")
                    Text("100% Completed").tag("completed_100")
                }
                .pickerStyle(.segmented)

                HStack {
                    Text("Playtime (min)").font(.subheadline)
                    Spacer()
                    TextField("0", text: $editPlaytime)
                        .keyboardType(.numberPad)
                        .multilineTextAlignment(.trailing)
                        .frame(width: 90)
                        .padding(8)
                        .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 8))
                }

                VStack(alignment: .leading) {
                    Text("Rating: \(String(format: "%.1f", editRating)) / 10").font(.subheadline)
                    Slider(value: $editRating, in: 0...10, step: 0.5)
                }

                VStack(alignment: .leading) {
                    Text("Personal Notes").font(.subheadline)
                    TextEditor(text: $editNotes)
                        .frame(minHeight: 110)
                        .padding(6)
                        .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 10))
                }

                Button {
                    Task { await saveOverview() }
                } label: {
                    Text("Save Changes").fontWeight(.bold).frame(maxWidth: .infinity).padding(.vertical, 10)
                }
                .buttonStyle(.borderedProminent)

                HStack {
                    Button(role: .destructive) {
                        Task { await deleteCurrentGame(blacklist: false) }
                    } label: {
                        Label("Delete Game", systemImage: "trash").frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.bordered)

                    if game.platform == "steam" {
                        Button(role: .destructive) {
                            Task { await deleteCurrentGame(blacklist: true) }
                        } label: {
                            Label("Delete & Blacklist", systemImage: "hand.raised.fill").frame(maxWidth: .infinity)
                        }
                        .buttonStyle(.bordered)
                    }
                }
            }
            .padding()
        }
    }

    private var artworkSection: some View {
        VStack(alignment: .leading, spacing: 14) {
            VStack(spacing: 10) {
                TextField("Custom Cover URL (600x900)", text: $editCover)
                    .textInputAutocapitalization(.never).autocorrectionDisabled()
                    .padding(10).background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 10))
                TextField("Custom Hero URL (1920x620)", text: $editHero)
                    .textInputAutocapitalization(.never).autocorrectionDisabled()
                    .padding(10).background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 10))
                Button("Save Artwork URLs") {
                    Task { await saveOverview() }
                }
                .buttonStyle(.borderedProminent)
            }
            .padding(.horizontal)

            Divider()

            VStack(alignment: .leading, spacing: 10) {
                Text("Search SteamGridDB").font(.headline)
                HStack {
                    TextField("Search title...", text: $artQuery)
                        .padding(10).background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 10))
                    Button("Search") {
                        Task {
                            if let res = try? await APIClient.shared.searchSteamGridDB(query: artQuery) {
                                artGames = Array(res.prefix(6))
                            }
                        }
                    }.buttonStyle(.borderedProminent)
                }

                ScrollView(.horizontal, showsIndicators: false) {
                    HStack {
                        ForEach(artGames) { ag in
                            Button(ag.name) {
                                Task {
                                    artGrids = (try? await APIClient.shared.getSteamGridDBGrids(gameId: ag.id)) ?? []
                                    artHeroes = (try? await APIClient.shared.getSteamGridDBHeroes(gameId: ag.id)) ?? []
                                }
                            }.buttonStyle(.bordered)
                        }
                    }
                }

                if !artGrids.isEmpty {
                    Text("Vertical Covers (Tap to Apply)").font(.subheadline.bold())
                    LazyVGrid(columns: [GridItem(.adaptive(minimum: 100))], spacing: 10) {
                        ForEach(artGrids.prefix(12)) { item in
                            Button {
                                editCover = item.url
                                Task { await saveOverview() }
                            } label: {
                                AsyncImage(url: URL(string: item.thumb ?? item.url)) { img in
                                    img.resizable().scaledToFill()
                                } placeholder: { Color.gray.opacity(0.2) }
                                .aspectRatio(2.0 / 3.0, contentMode: .fit)
                                .clipShape(RoundedRectangle(cornerRadius: 10))
                            }
                        }
                    }
                }

                if !artHeroes.isEmpty {
                    Text("Hero Banners (Tap to Apply)").font(.subheadline.bold())
                    LazyVGrid(columns: [GridItem(.adaptive(minimum: 180))], spacing: 10) {
                        ForEach(artHeroes.prefix(8)) { item in
                            Button {
                                editHero = item.url
                                Task { await saveOverview() }
                            } label: {
                                AsyncImage(url: URL(string: item.thumb ?? item.url)) { img in
                                    img.resizable().scaledToFill()
                                } placeholder: { Color.gray.opacity(0.2) }
                                .aspectRatio(1920.0 / 620.0, contentMode: .fit)
                                .clipShape(RoundedRectangle(cornerRadius: 10))
                            }
                        }
                    }
                }
            }
            .padding(.horizontal)
        }
    }

    private var addAchSheet: some View {
        NavigationStack {
            Form {
                TextField("Achievement Title", text: $newAchName)
                TextField("Unlock Description", text: $newAchDesc)
            }
            .navigationTitle("Add Achievement")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { showAddAch = false } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Add") {
                        Task {
                            do {
                                _ = try await APIClient.shared.createAchievement(gameId: game.id, name: newAchName, description: newAchDesc)
                                newAchName = ""; newAchDesc = ""; showAddAch = false
                                await loadDetail(); await appState.refreshLibraryAndSync()
                            } catch { appState.showToast(error.localizedDescription, isError: true) }
                        }
                    }.disabled(newAchName.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            }
        }
    }

    private var steamImportSheet: some View {
        NavigationStack {
            Form {
                Section("Import Official Steam Achievement Schema") {
                    TextField("Steam AppID (e.g. 1245620)", text: $importAppId).keyboardType(.numberPad)
                }
            }
            .navigationTitle("Import Steam Schema")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { showSteamImport = false } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Import") {
                        Task {
                            do {
                                let msg = try await APIClient.shared.importSteamSchema(gameId: game.id, appId: importAppId)
                                showSteamImport = false
                                appState.showToast(msg)
                                await loadDetail(); await appState.refreshLibraryAndSync()
                            } catch { appState.showToast(error.localizedDescription, isError: true) }
                        }
                    }.disabled(importAppId.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            }
        }
    }

    private var retroSheet: some View {
        NavigationStack {
            Form {
                Section("Search RetroAchievements") {
                    HStack {
                        TextField("Game Title", text: $raQuery)
                        Button("Search") {
                            Task {
                                raResults = (try? await APIClient.shared.searchRetro(title: raQuery)) ?? []
                            }
                        }
                    }
                    ForEach(raResults.prefix(8)) { r in
                        Button("\(r.title) (\(r.console ?? ""))") {
                            Task { await runRetroSync(id: String(r.id)) }
                        }
                    }
                }
                Section("Or Sync by RetroAchievements Game ID") {
                    HStack {
                        TextField("RA Game ID", text: $raGameId).keyboardType(.numberPad)
                        Button("Sync") { Task { await runRetroSync(id: raGameId) } }
                    }
                }
            }
            .navigationTitle("RetroAchievements")
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button("Close") { showRetroSheet = false } } }
        }
    }

    private func runRetroSync(id: String) async {
        do {
            let msg = try await APIClient.shared.syncRetro(gameId: game.id, retroGameId: id)
            showRetroSheet = false
            appState.showToast(msg)
            await loadDetail(); await appState.refreshLibraryAndSync()
        } catch {
            appState.showToast(error.localizedDescription, isError: true)
        }
    }

    private func hydrateForm(from g: Game) {
        editTitle = g.title
        editPlatform = g.platform
        editStatus = g.status
        editPlaytime = String(g.playtime_minutes)
        editRating = g.user_rating ?? 0
        editNotes = g.notes ?? ""
        editCover = g.cover_image ?? ""
        editHero = g.hero_image ?? ""
        artQuery = g.title
        raQuery = g.title
    }

    private func loadDetail() async {
        achievements = OfflineStore.shared.loadAchievements(gameId: game.id)
        if let (liveGame, liveAchs) = try? await APIClient.shared.getGameDetail(id: game.id) {
            game = liveGame
            achievements = liveAchs
            hydrateForm(from: liveGame)
            OfflineStore.shared.cacheAchievements(gameId: game.id, achievements: liveAchs)
        }
    }

    private func toggleAchievement(_ ach: Achievement) async {
        let next = !ach.isUnlockedBool
        appState.hapticImpact(next ? .medium : .light)

        // Optimistic offline update
        if let pid = appState.activeProfile?.id {
            OfflineStore.shared.optimisticToggleAchievement(profileId: pid, gameId: game.id, achievementId: ach.id, isUnlocked: next)
            achievements = OfflineStore.shared.loadAchievements(gameId: game.id)
            if let updatedG = OfflineStore.shared.loadGames(profileId: pid).first(where: { $0.id == game.id }) {
                game = updatedG
            }
            appState.games = OfflineStore.shared.loadGames(profileId: pid)
        }

        do {
            _ = try await APIClient.shared.toggleAchievement(id: ach.id, isUnlocked: next)
            await loadDetail()
            await appState.refreshLibraryAndSync()
        } catch {
            appState.sync.enqueue(
                method: "PATCH",
                endpoint: "/achievements/\(ach.id)/toggle",
                jsonBody: ["is_unlocked": next],
                description: "Toggle \(ach.display_name)"
            )
            appState.showToast("Saved offline — queued for cloud sync")
        }
    }

    private func deleteAchievement(_ ach: Achievement) async {
        do {
            try await APIClient.shared.deleteAchievement(id: ach.id)
            await loadDetail()
            await appState.refreshLibraryAndSync()
        } catch {
            appState.showToast(error.localizedDescription, isError: true)
        }
    }

    private func saveOverview() async {
        let body: [String: Any] = [
            "title": editTitle,
            "platform": editPlatform,
            "status": editStatus,
            "playtime_minutes": Int(editPlaytime) ?? 0,
            "user_rating": editRating,
            "notes": editNotes,
            "cover_image": editCover,
            "hero_image": editHero
        ]
        do {
            let updated = try await APIClient.shared.updateGame(id: game.id, body: body)
            game = updated
            await appState.refreshLibraryAndSync()
            appState.hapticSuccess()
            appState.showToast("Saved!")
        } catch {
            appState.sync.enqueue(method: "PUT", endpoint: "/games/\(game.id)", jsonBody: body, description: "Update \(game.title)")
            appState.showToast("Saved offline — queued for cloud sync")
        }
    }

    private func deleteCurrentGame(blacklist: Bool) async {
        do {
            try await APIClient.shared.deleteGame(id: game.id, blacklist: blacklist)
            await appState.refreshLibraryAndSync()
            appState.showToast(blacklist ? "Deleted & Blacklisted" : "Game deleted")
            dismiss()
        } catch {
            appState.sync.enqueue(method: "DELETE", endpoint: "/games/\(game.id)", jsonBody: ["blacklist": blacklist], description: "Delete \(game.title)")
            dismiss()
        }
    }
}
