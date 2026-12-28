import SwiftUI

struct LibraryView: View {
    @EnvironmentObject var appState: AppState
    @ObservedObject var sync = SyncEngine.shared

    @Binding var showAddGame: Bool
    @Binding var showSteamSync: Bool

    @State private var searchText = ""
    @State private var selectedPlatform = "all"
    @State private var selectedStatus = "all"
    @State private var sortOrder = "last_played"

    private let gridColumns = [GridItem(.adaptive(minimum: 155, maximum: 220), spacing: 14)]

    private var filteredGames: [Game] {
        var list = appState.games

        if selectedPlatform != "all" {
            list = list.filter { $0.platform == selectedPlatform }
        }
        if selectedStatus != "all" {
            list = list.filter { $0.status == selectedStatus }
        }
        if !searchText.trimmingCharacters(in: .whitespaces).isEmpty {
            let q = searchText.lowercased()
            list = list.filter { $0.title.lowercased().contains(q) }
        }

        switch sortOrder {
        case "title_asc":
            list.sort { $0.title.localizedCaseInsensitiveCompare($1.title) == .orderedAscending }
        case "completion_desc":
            list.sort { $0.completionPercent > $1.completionPercent }
        case "playtime_desc":
            list.sort { $0.playtime_minutes > $1.playtime_minutes }
        default:
            list.sort { ($0.last_played_at ?? $0.updated_at ?? "") > ($1.last_played_at ?? $1.updated_at ?? "") }
        }
        return list
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                // Platform filter strip
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        filterPill(title: appState.t("All", es: "Todos"), color: nil, active: selectedPlatform == "all") {
                            selectedPlatform = "all"
                        }
                        ForEach(appState.platforms) { plat in
                            filterPill(title: plat.name, color: Color(hex: plat.color), active: selectedPlatform == plat.id) {
                                selectedPlatform = plat.id
                            }
                        }
                    }
                    .padding(.horizontal)
                }

                // Status filter strip
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        statusPill("all", appState.t("All", es: "Todos"))
                        statusPill("unplayed", appState.t("Backlog", es: "Pendiente"))
                        statusPill("playing", appState.t("Playing", es: "Jugando"))
                        statusPill("finished", appState.t("Finished", es: "Terminado"))
                        statusPill("completed_100", "★ 100%")
                    }
                    .padding(.horizontal)
                }

                if filteredGames.isEmpty {
                    VStack(spacing: 12) {
                        Image(systemName: "gamecontroller")
                            .font(.system(size: 42))
                            .foregroundStyle(.secondary)
                        Text(appState.t("No games found", es: "No se encontraron juegos"))
                            .font(.headline)
                        Text(appState.t("Add a game manually or sync your Steam library.", es: "Añade un juego o sincroniza Steam."))
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                    }
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 64)
                } else {
                    LazyVGrid(columns: gridColumns, spacing: 14) {
                        ForEach(filteredGames) { game in
                            NavigationLink {
                                GameDetailView(game: game)
                            } label: {
                                GameCardView(game: game, platforms: appState.platforms)
                            }
                            .buttonStyle(.plain)
                        }
                    }
                    .padding(.horizontal)
                }
            }
            .padding(.vertical, 10)
        }
        .searchable(text: $searchText, prompt: appState.t("Search library...", es: "Buscar juegos..."))
        .refreshable {
            await appState.refreshLibraryAndSync()
        }
        .navigationTitle(appState.t("Library", es: "Biblioteca"))
        .toolbar {
            ToolbarItem(placement: .navigationBarLeading) {
                Button {
                    Task { await appState.refreshLibraryAndSync() }
                } label: {
                    SyncStatusPill(state: sync.state)
                }
            }
            ToolbarItemGroup(placement: .navigationBarTrailing) {
                Menu {
                    Picker("Sort", selection: $sortOrder) {
                        Text("Recently Played").tag("last_played")
                        Text("Title (A-Z)").tag("title_asc")
                        Text("Completion %").tag("completion_desc")
                        Text("Most Played").tag("playtime_desc")
                    }
                } label: {
                    Image(systemName: "arrow.up.arrow.down")
                }

                Button { showSteamSync = true } label: {
                    Image(systemName: "arrow.triangle.2.circlepath")
                }
                Button { showAddGame = true } label: {
                    Image(systemName: "plus")
                }
            }
        }
    }

    private func filterPill(title: String, color: Color?, active: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack(spacing: 6) {
                if let c = color { Circle().fill(c).frame(width: 8, height: 8) }
                Text(title).font(.caption.weight(.semibold))
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 7)
            .background(active ? appState.accentColor : Color(.secondarySystemBackground), in: Capsule())
            .foregroundStyle(active ? .white : .primary)
        }
        .buttonStyle(.plain)
    }

    private func statusPill(_ value: String, _ label: String) -> some View {
        filterPill(title: label, color: nil, active: selectedStatus == value) {
            selectedStatus = value
        }
    }
}

struct GameCardView: View {
    let game: Game
    let platforms: [CustomPlatform]

    private var platformInfo: (String, Color) {
        if let p = platforms.first(where: { $0.id == game.platform }) {
            return (p.name, Color(hex: p.color))
        }
        return (game.platform.uppercased(), .gray)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            ZStack(alignment: .topLeading) {
                if let cov = game.cover_image, !cov.isEmpty, let url = URL(string: cov) {
                    AsyncImage(url: url) { phase in
                        switch phase {
                        case .success(let image):
                            image.resizable().scaledToFill()
                        default:
                            coverPlaceholder
                        }
                    }
                } else {
                    coverPlaceholder
                }

                HStack {
                    HStack(spacing: 4) {
                        Circle().fill(platformInfo.1).frame(width: 7, height: 7)
                        Text(platformInfo.0).font(.caption2.bold())
                    }
                    .padding(.horizontal, 8)
                    .padding(.vertical, 4)
                    .background(.ultraThinMaterial, in: Capsule())

                    Spacer()

                    if game.isCompleted100 {
                        Label("100%", systemImage: "crown.fill")
                            .font(.caption2.bold())
                            .padding(.horizontal, 7)
                            .padding(.vertical, 4)
                            .background(Color.yellow, in: Capsule())
                            .foregroundStyle(.black)
                    } else if game.isShared {
                        Text("Shared")
                            .font(.caption2.bold())
                            .padding(.horizontal, 7)
                            .padding(.vertical, 4)
                            .background(Color.purple.opacity(0.9), in: Capsule())
                            .foregroundStyle(.white)
                    }
                }
                .padding(8)
            }
            .aspectRatio(2.0 / 3.0, contentMode: .fit)
            .clipped()

            VStack(alignment: .leading, spacing: 6) {
                Text(game.title)
                    .font(.subheadline.bold())
                    .lineLimit(2)
                    .frame(minHeight: 36, alignment: .topLeading)

                HStack {
                    Text("\(String(format: "%.1f", game.playtimeHours)) hrs")
                    Spacer()
                    if game.total_achievements > 0 {
                        Text("\(game.unlocked_achievements)/\(game.total_achievements) (\(game.completionPercent)%)")
                    } else {
                        Text("—")
                    }
                }
                .font(.caption2)
                .foregroundStyle(.secondary)

                if game.total_achievements > 0 {
                    ProgressView(value: Double(game.unlocked_achievements), total: Double(max(1, game.total_achievements)))
                        .tint(game.isCompleted100 ? .yellow : nil)
                }
            }
            .padding(10)
        }
        .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 16, style: .continuous))
        .overlay(
            RoundedRectangle(cornerRadius: 16, style: .continuous)
                .stroke(game.isCompleted100 ? Color.yellow.opacity(0.6) : Color.primary.opacity(0.08), lineWidth: game.isCompleted100 ? 1.5 : 1)
        )
    }

    private var coverPlaceholder: some View {
        ZStack {
            LinearGradient(colors: [Color(.systemGray5), Color(.systemGray6)], startPoint: .topLeading, endPoint: .bottomTrailing)
            VStack(spacing: 8) {
                Image(systemName: "gamecontroller.fill").font(.title).foregroundStyle(.secondary)
                Text(game.title).font(.caption.bold()).multilineTextAlignment(.center).foregroundStyle(.secondary).padding(.horizontal, 8)
            }
        }
    }
}
