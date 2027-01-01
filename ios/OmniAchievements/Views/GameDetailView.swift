import SwiftUI

struct GameDetailView: View {
    @EnvironmentObject var appState: AppState
    @Environment(\.dismiss) var dismiss
    @Environment(\.colorScheme) var scheme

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

    private var cardBg: Color {
        scheme == .dark ? Color(hex: "#131b2e").opacity(0.92) : Color.white
    }

    private var filteredAchievements: [Achievement] {
        switch achFilter {
        case "unlocked": return achievements.filter { $0.isUnlockedBool }
        case "locked": return achievements.filter { !$0.isUnlockedBool }
        default: return achievements
        }
    }

    private var completionRatio: Double {
        guard game.total_achievements > 0 else { return 0 }
        return Double(game.unlocked_achievements) / Double(game.total_achievements)
    }

    var body: some View {
        ZStack {
            AmbientShowcaseBackground()

            ScrollView {
                VStack(spacing: 16) {
                    heroHeader

                    // Floating quick stats strip
                    HStack(spacing: 10) {
                        statChip(
                            icon: "clock.fill",
                            text: "\(String(format: "%.1f", game.playtimeHours)) hrs",
                            color: .cyan
                        )
                        statChip(
                            icon: "trophy.fill",
                            text: "\(game.unlocked_achievements)/\(game.total_achievements)",
                            color: game.isCompleted100 ? Color(hex: "#eab308") : appState.accentColor
                        )
                        if let rating = game.user_rating, rating > 0 {
                            statChip(
                                icon: "star.fill",
                                text: String(format: "%.1f", rating),
                                color: .orange
                            )
                        }
                        Spacer(minLength: 0)
                    }
                    .padding(.horizontal, 16)

                    Picker("Section", selection: $selectedTab) {
                        Text(appState.t("Achievements", es: "Logros")).tag(0)
                        Text(appState.t("Overview", es: "Resumen")).tag(1)
                        Text(appState.t("Artwork", es: "Portadas")).tag(2)
                    }
                    .pickerStyle(.segmented)
                    .padding(.horizontal, 16)

                    if selectedTab == 0 {
                        achievementsSection
                    } else if selectedTab == 1 {
                        overviewSection
                    } else {
                        artworkSection
                    }
                }
                .padding(.bottom, 36)
            }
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

    private func statChip(icon: String, text: String, color: Color) -> some View {
        HStack(spacing: 5) {
            Image(systemName: icon).foregroundStyle(color)
            Text(text).fontWeight(.semibold)
        }
        .font(.caption)
        .padding(.horizontal, 11)
        .padding(.vertical, 6)
        .background(cardBg, in: Capsule())
        .overlay(Capsule().stroke(Color.primary.opacity(0.08), lineWidth: 1))
    }

    /// Strictly width-bounded full-bleed cinematic hero (fixes horizontal clipping in ScrollView!).
    private var heroHeader: some View {
        ZStack(alignment: .bottomLeading) {
            // Color.clear locks layout width to the ScrollView's viewport width so scaledToFill never expands VStack!
            Color.clear
                .frame(height: 230)
                .overlay {
                    GeometryReader { geo in
                        if let hero = (game.hero_image?.isEmpty == false ? game.hero_image : game.banner_image),
                           let url = URL(string: hero) {
                            AsyncImage(url: url) { phase in
                                switch phase {
                                case .success(let image):
                                    image
                                        .resizable()
                                        .scaledToFill()
                                        .frame(width: geo.size.width, height: geo.size.height)
                                        .clipped()
                                default:
                                    heroFallbackGradient
                                }
                            }
                        } else {
                            heroFallbackGradient
                        }
                    }
                }
                .clipped()

            LinearGradient(
                colors: [
                    Color.black.opacity(0.15),
                    Color.black.opacity(0.55),
                    Color.black.opacity(0.92)
                ],
                startPoint: .top,
                endPoint: .bottom
            )

            HStack(alignment: .bottom, spacing: 14) {
                if let cov = game.cover_image, !cov.isEmpty, let url = URL(string: cov) {
                    Color.clear
                        .frame(width: 76, height: 112)
                        .overlay {
                            AsyncImage(url: url) { phase in
                                switch phase {
                                case .success(let img): img.resizable().scaledToFill()
                                default: Color.gray.opacity(0.3)
                                }
                            }
                        }
                        .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                        .overlay(
                            RoundedRectangle(cornerRadius: 12, style: .continuous)
                                .stroke(game.isCompleted100 ? Color(hex: "#facc15") : Color.white.opacity(0.3), lineWidth: game.isCompleted100 ? 2 : 1)
                        )
                        .shadow(color: Color.black.opacity(0.55), radius: 10, y: 4)
                }

                VStack(alignment: .leading, spacing: 6) {
                    HStack(spacing: 6) {
                        Text(game.platform.uppercased())
                            .font(.caption2.weight(.heavy))
                            .padding(.horizontal, 8)
                            .padding(.vertical, 3)
                            .background(.ultraThinMaterial, in: Capsule())
                            .foregroundStyle(.white)

                        if game.isCompleted100 {
                            Label("100%", systemImage: "crown.fill")
                                .font(.caption2.weight(.heavy))
                                .padding(.horizontal, 8)
                                .padding(.vertical, 3)
                                .background(
                                    LinearGradient(colors: [Color(hex: "#fde047"), Color(hex: "#eab308")], startPoint: .leading, endPoint: .trailing),
                                    in: Capsule()
                                )
                                .foregroundStyle(.black)
                        }
                    }

                    Text(game.title)
                        .font(.title3.weight(.heavy))
                        .foregroundStyle(.white)
                        .lineLimit(2)
                        .fixedSize(horizontal: false, vertical: true)
                }
                .frame(maxWidth: .infinity, alignment: .leading)

                CircularProgressRing(
                    progress: completionRatio,
                    isPlatinum: game.isCompleted100,
                    accent: appState.accentColor,
                    size: 54,
                    lineWidth: 5
                )
                .environment(\.colorScheme, .dark)
            }
            .padding(.horizontal, 16)
            .padding(.bottom, 16)
        }
        .frame(maxWidth: .infinity)
    }

    private var heroFallbackGradient: some View {
        LinearGradient(
            colors: [appState.accentColor.opacity(0.65), Color(hex: "#0f172a")],
            startPoint: .topLeading,
            endPoint: .bottomTrailing
        )
    }

    private var achievementsSection: some View {
        VStack(alignment: .leading, spacing: 12) {
            // Clean non-overflowing action bar (AI Architect pill + native Tools Menu)
            HStack(spacing: 10) {
                Button {
                    showAiSheet = true
                } label: {
                    Label(appState.t("AI Architect", es: "Arquitecto IA"), systemImage: "sparkles")
                        .font(.subheadline.weight(.bold))
                        .padding(.horizontal, 14)
                        .padding(.vertical, 9)
                        .background(
                            LinearGradient(colors: [appState.accentColor, .cyan], startPoint: .leading, endPoint: .trailing),
                            in: Capsule()
                        )
                        .foregroundStyle(.white)
                        .shadow(color: appState.accentColor.opacity(0.35), radius: 8, y: 3)
                }
                .buttonStyle(.plain)

                Spacer()

                Menu {
                    Button { showAddAch = true } label: {
                        Label(appState.t("Add Custom Achievement", es: "Añadir Logro Personalizado"), systemImage: "plus.circle")
                    }
                    Button { showSteamImport = true } label: {
                        Label(appState.t("Import Steam Schema", es: "Importar de Steam (AppID)"), systemImage: "square.and.arrow.down")
                    }
                    Button { showRetroSheet = true } label: {
                        Label("RetroAchievements", systemImage: "dpad.fill")
                    }
                } label: {
                    Label(appState.t("Manage", es: "Añadir / Importar"), systemImage: "plus.circle.fill")
                        .font(.subheadline.weight(.semibold))
                        .padding(.horizontal, 13)
                        .padding(.vertical, 9)
                        .background(cardBg, in: Capsule())
                        .overlay(Capsule().stroke(Color.primary.opacity(0.12), lineWidth: 1))
                }
            }
            .padding(.horizontal, 16)

            // Localized filter pills
            let unlockedCount = achievements.filter { $0.isUnlockedBool }.count
            let lockedCount = achievements.count - unlockedCount
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) {
                    achFilterPill("all", appState.t("All", es: "Todos") + " (\(achievements.count))")
                    achFilterPill("unlocked", appState.t("Unlocked", es: "Desbloqueados") + " (\(unlockedCount))")
                    achFilterPill("locked", appState.t("Locked", es: "Bloqueados") + " (\(lockedCount))")
                }
                .padding(.horizontal, 16)
            }

            if filteredAchievements.isEmpty {
                VStack(spacing: 10) {
                    Image(systemName: "trophy.fill")
                        .font(.system(size: 38))
                        .foregroundStyle(appState.accentColor.opacity(0.6))
                    Text(appState.t("No achievements here yet", es: "Aún no hay logros aquí"))
                        .font(.headline)
                    Text(appState.t("Use AI Architect or tap Manage to import from Steam or RetroAchievements.", es: "Usa Arquitecto IA o pulsa Añadir / Importar para traer logros de Steam o RetroAchievements."))
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .multilineTextAlignment(.center)
                }
                .frame(maxWidth: .infinity)
                .padding(32)
                .background(cardBg, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
                .padding(.horizontal, 16)
            } else {
                LazyVStack(spacing: 10) {
                    ForEach(filteredAchievements) { ach in
                        achievementRow(ach)
                    }
                }
                .padding(.horizontal, 16)
            }
        }
    }

    private func achFilterPill(_ key: String, _ label: String) -> some View {
        Button {
            appState.hapticImpact(.light)
            achFilter = key
        } label: {
            Text(label)
                .font(.caption.weight(.bold))
                .padding(.horizontal, 13)
                .padding(.vertical, 7)
                .background(achFilter == key ? appState.accentColor : cardBg, in: Capsule())
                .overlay(Capsule().stroke(achFilter == key ? Color.clear : Color.primary.opacity(0.1), lineWidth: 1))
                .foregroundStyle(achFilter == key ? .white : .primary)
        }
        .buttonStyle(.plain)
    }

    private func achievementRow(_ ach: Achievement) -> some View {
        let unlocked = ach.isUnlockedBool
        return HStack(spacing: 12) {
            achievementIcon(ach)

            VStack(alignment: .leading, spacing: 4) {
                Text(ach.localizedTitle(lang: appState.lang))
                    .font(.subheadline.weight(.bold))
                    .foregroundStyle(.primary)
                    .fixedSize(horizontal: false, vertical: true)

                let desc = ach.localizedDescription(lang: appState.lang)
                if !desc.isEmpty {
                    Text(desc)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .lineLimit(3)
                        .fixedSize(horizontal: false, vertical: true)
                }

                if unlocked, let dateStr = ach.unlocked_at, dateStr.count >= 10 {
                    Label(String(dateStr.prefix(10)), systemImage: "checkmark.seal.fill")
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(Color(hex: "#eab308"))
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)

            Button {
                Task { await toggleAchievement(ach) }
            } label: {
                ZStack {
                    Circle()
                        .fill(unlocked ? Color(hex: "#eab308").opacity(0.2) : Color.primary.opacity(0.06))
                        .frame(width: 38, height: 38)
                    Image(systemName: unlocked ? "trophy.fill" : "circle")
                        .font(.system(size: 17, weight: .bold))
                        .foregroundStyle(unlocked ? Color(hex: "#eab308") : .secondary)
                }
            }
            .buttonStyle(.plain)
        }
        .padding(12)
        .background(
            RoundedRectangle(cornerRadius: 16, style: .continuous)
                .fill(unlocked
                      ? (scheme == .dark ? Color(hex: "#18223a") : Color.white)
                      : cardBg)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 16, style: .continuous)
                .stroke(
                    unlocked ? appState.accentColor.opacity(0.45) : Color.primary.opacity(0.07),
                    lineWidth: unlocked ? 1.3 : 1
                )
        )
        .shadow(color: Color.black.opacity(scheme == .dark ? 0.25 : 0.05), radius: 8, y: 3)
        .contextMenu {
            Button(role: .destructive) {
                Task { await deleteAchievement(ach) }
            } label: {
                Label(appState.t("Delete Achievement", es: "Eliminar Logro"), systemImage: "trash")
            }
        }
    }

    @ViewBuilder
    private func achievementIcon(_ ach: Achievement) -> some View {
        let unlocked = ach.isUnlockedBool
        let iconStr = unlocked ? (ach.icon_unlocked ?? ach.icon_locked ?? "") : (ach.icon_locked ?? ach.icon_unlocked ?? "")
        ZStack {
            if iconStr.hasPrefix("http"), let url = URL(string: iconStr) {
                Color.clear
                    .frame(width: 50, height: 50)
                    .overlay {
                        AsyncImage(url: url) { phase in
                            switch phase {
                            case .success(let image): image.resizable().scaledToFill()
                            default: trophyPlaceholder(unlocked: unlocked)
                            }
                        }
                    }
                    .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                    .opacity(unlocked ? 1.0 : 0.45)
            } else {
                trophyPlaceholder(unlocked: unlocked)
            }
        }
        .overlay(
            RoundedRectangle(cornerRadius: 12, style: .continuous)
                .stroke(
                    unlocked
                        ? LinearGradient(colors: [Color(hex: "#facc15"), appState.accentColor], startPoint: .topLeading, endPoint: .bottomTrailing)
                        : LinearGradient(colors: [Color.primary.opacity(0.1), Color.primary.opacity(0.05)], startPoint: .top, endPoint: .bottom),
                    lineWidth: unlocked ? 2 : 1
                )
        )
    }

    private func trophyPlaceholder(unlocked: Bool) -> some View {
        ZStack {
            RoundedRectangle(cornerRadius: 12, style: .continuous)
                .fill(unlocked ? appState.accentColor.opacity(0.22) : Color(.tertiarySystemBackground))
            Image(systemName: unlocked ? "trophy.fill" : "lock.fill")
                .foregroundStyle(unlocked ? Color(hex: "#eab308") : .secondary)
        }
        .frame(width: 50, height: 50)
    }

    private var overviewSection: some View {
        VStack(alignment: .leading, spacing: 14) {
            VStack(alignment: .leading, spacing: 12) {
                Text(appState.t("Game Title", es: "Título del Juego")).font(.caption.bold()).foregroundStyle(.secondary)
                TextField("Title", text: $editTitle)
                    .padding(11).background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 12))

                HStack {
                    Text(appState.t("Platform", es: "Plataforma")).font(.subheadline.weight(.semibold))
                    Spacer()
                    Picker("Platform", selection: $editPlatform) {
                        ForEach(appState.platforms) { p in Text(p.name).tag(p.id) }
                    }
                    .pickerStyle(.menu)
                }

                Text(appState.t("Backlog Status", es: "Estado")).font(.caption.bold()).foregroundStyle(.secondary)
                Picker("Status", selection: $editStatus) {
                    Text(appState.t("Backlog", es: "Pendiente")).tag("unplayed")
                    Text(appState.t("Playing", es: "Jugando")).tag("playing")
                    Text(appState.t("Finished", es: "Terminado")).tag("finished")
                    Text("100%").tag("completed_100")
                }
                .pickerStyle(.segmented)

                HStack {
                    Text(appState.t("Playtime (minutes)", es: "Tiempo jugado (min)")).font(.subheadline.weight(.semibold))
                    Spacer()
                    TextField("0", text: $editPlaytime)
                        .keyboardType(.numberPad)
                        .multilineTextAlignment(.trailing)
                        .frame(width: 96)
                        .padding(8)
                        .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 10))
                }

                VStack(alignment: .leading, spacing: 4) {
                    Text(appState.t("Rating", es: "Valoración") + ": \(String(format: "%.1f", editRating)) / 10")
                        .font(.subheadline.weight(.semibold))
                    Slider(value: $editRating, in: 0...10, step: 0.5)
                }

                VStack(alignment: .leading, spacing: 4) {
                    Text(appState.t("Personal Notes", es: "Notas Personales")).font(.subheadline.weight(.semibold))
                    TextEditor(text: $editNotes)
                        .frame(minHeight: 110)
                        .padding(6)
                        .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 12))
                }

                Button {
                    Task { await saveOverview() }
                } label: {
                    Text(appState.t("Save Changes", es: "Guardar Cambios"))
                        .fontWeight(.bold)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 10)
                }
                .buttonStyle(.borderedProminent)

                HStack(spacing: 10) {
                    Button(role: .destructive) {
                        Task { await deleteCurrentGame(blacklist: false) }
                    } label: {
                        Label(appState.t("Delete", es: "Eliminar"), systemImage: "trash").frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.bordered)

                    if game.platform == "steam" {
                        Button(role: .destructive) {
                            Task { await deleteCurrentGame(blacklist: true) }
                        } label: {
                            Label(appState.t("Blacklist", es: "Bloquear"), systemImage: "hand.raised.fill").frame(maxWidth: .infinity)
                        }
                        .buttonStyle(.bordered)
                    }
                }
            }
            .padding(16)
            .background(cardBg, in: RoundedRectangle(cornerRadius: 20, style: .continuous))
            .overlay(RoundedRectangle(cornerRadius: 20, style: .continuous).stroke(Color.primary.opacity(0.08), lineWidth: 1))
            .padding(.horizontal, 16)
        }
    }

    private var artworkSection: some View {
        VStack(alignment: .leading, spacing: 14) {
            VStack(spacing: 10) {
                TextField(appState.t("Custom Cover URL (600x900)", es: "URL Portada Vertical (600x900)"), text: $editCover)
                    .textInputAutocapitalization(.never).autocorrectionDisabled()
                    .padding(10).background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 12))
                TextField(appState.t("Custom Hero URL (1920x620)", es: "URL Banner Hero (1920x620)"), text: $editHero)
                    .textInputAutocapitalization(.never).autocorrectionDisabled()
                    .padding(10).background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 12))
                Button(appState.t("Save Artwork URLs", es: "Guardar Portadas")) {
                    Task { await saveOverview() }
                }
                .buttonStyle(.borderedProminent)
            }
            .padding(16)
            .background(cardBg, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
            .padding(.horizontal, 16)

            VStack(alignment: .leading, spacing: 12) {
                Text(appState.t("Search SteamGridDB", es: "Buscar en SteamGridDB")).font(.headline)
                HStack {
                    TextField(appState.t("Search title...", es: "Buscar título..."), text: $artQuery)
                        .padding(10).background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 12))
                    Button(appState.t("Search", es: "Buscar")) {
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
                    Text(appState.t("Vertical Covers (Tap to Apply)", es: "Portadas Verticales (Toca para Aplicar)")).font(.subheadline.bold())
                    LazyVGrid(columns: [GridItem(.adaptive(minimum: 100))], spacing: 10) {
                        ForEach(artGrids.prefix(12)) { item in
                            Button {
                                editCover = item.url
                                Task { await saveOverview() }
                            } label: {
                                Color.clear
                                    .aspectRatio(2.0 / 3.0, contentMode: .fit)
                                    .overlay {
                                        AsyncImage(url: URL(string: item.thumb ?? item.url)) { img in
                                            img.resizable().scaledToFill()
                                        } placeholder: { Color.gray.opacity(0.2) }
                                    }
                                    .clipShape(RoundedRectangle(cornerRadius: 12))
                            }
                        }
                    }
                }

                if !artHeroes.isEmpty {
                    Text(appState.t("Hero Banners (Tap to Apply)", es: "Banners Hero (Toca para Aplicar)")).font(.subheadline.bold())
                    LazyVGrid(columns: [GridItem(.adaptive(minimum: 180))], spacing: 10) {
                        ForEach(artHeroes.prefix(8)) { item in
                            Button {
                                editHero = item.url
                                Task { await saveOverview() }
                            } label: {
                                Color.clear
                                    .aspectRatio(1920.0 / 620.0, contentMode: .fit)
                                    .overlay {
                                        AsyncImage(url: URL(string: item.thumb ?? item.url)) { img in
                                            img.resizable().scaledToFill()
                                        } placeholder: { Color.gray.opacity(0.2) }
                                    }
                                    .clipShape(RoundedRectangle(cornerRadius: 12))
                            }
                        }
                    }
                }
            }
            .padding(16)
            .background(cardBg, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
            .padding(.horizontal, 16)
        }
    }

    private var addAchSheet: some View {
        NavigationStack {
            Form {
                TextField(appState.t("Achievement Title", es: "Título del Logro"), text: $newAchName)
                TextField(appState.t("Unlock Description", es: "Descripción"), text: $newAchDesc)
            }
            .navigationTitle(appState.t("Add Achievement", es: "Añadir Logro"))
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(appState.t("Cancel", es: "Cancelar")) { showAddAch = false } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(appState.t("Add", es: "Añadir")) {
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
                Section(appState.t("Import Official Steam Achievement Schema", es: "Importar Logros Oficiales de Steam")) {
                    TextField("Steam AppID (e.g. 1245620)", text: $importAppId).keyboardType(.numberPad)
                }
            }
            .navigationTitle(appState.t("Import Steam Schema", es: "Importar de Steam"))
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(appState.t("Cancel", es: "Cancelar")) { showSteamImport = false } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(appState.t("Import", es: "Importar")) {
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
                Section(appState.t("Search RetroAchievements", es: "Buscar en RetroAchievements")) {
                    HStack {
                        TextField(appState.t("Game Title", es: "Título"), text: $raQuery)
                        Button(appState.t("Search", es: "Buscar")) {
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
                Section(appState.t("Or Sync by RetroAchievements Game ID", es: "O sincronizar por ID de RetroAchievements")) {
                    HStack {
                        TextField("RA Game ID", text: $raGameId).keyboardType(.numberPad)
                        Button("Sync") { Task { await runRetroSync(id: raGameId) } }
                    }
                }
            }
            .navigationTitle("RetroAchievements")
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button(appState.t("Close", es: "Cerrar")) { showRetroSheet = false } } }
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
        let wasCompleted = game.isCompleted100

        if let pid = appState.activeProfile?.id {
            OfflineStore.shared.optimisticToggleAchievement(profileId: pid, gameId: game.id, achievementId: ach.id, isUnlocked: next)
            achievements = OfflineStore.shared.loadAchievements(gameId: game.id)
            if let updatedG = OfflineStore.shared.loadGames(profileId: pid).first(where: { $0.id == game.id }) {
                game = updatedG
            }
            appState.games = OfflineStore.shared.loadGames(profileId: pid)
        }

        if next {
            let reached100 = !wasCompleted && game.total_achievements > 0 && game.unlocked_achievements == game.total_achievements
            appState.triggerTrophyUnlock(
                title: ach.localizedTitle(lang: appState.lang),
                gameTitle: game.title,
                iconURL: ach.icon_unlocked,
                reached100: reached100
            )
        } else {
            appState.hapticImpact(.light)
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
            appState.showToast(appState.t("Saved offline — queued for sync", es: "Guardado sin conexión — en cola"))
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
            appState.showToast(appState.t("Saved!", es: "¡Guardado!"))
        } catch {
            appState.sync.enqueue(method: "PUT", endpoint: "/games/\(game.id)", jsonBody: body, description: "Update \(game.title)")
            appState.showToast(appState.t("Saved offline — queued for sync", es: "Guardado sin conexión"))
        }
    }

    private func deleteCurrentGame(blacklist: Bool) async {
        do {
            try await APIClient.shared.deleteGame(id: game.id, blacklist: blacklist)
            await appState.refreshLibraryAndSync()
            appState.showToast(blacklist ? appState.t("Deleted & Blacklisted", es: "Eliminado y Bloqueado") : appState.t("Game deleted", es: "Juego eliminado"))
            dismiss()
        } catch {
            appState.sync.enqueue(method: "DELETE", endpoint: "/games/\(game.id)", jsonBody: ["blacklist": blacklist], description: "Delete \(game.title)")
            dismiss()
        }
    }
}
