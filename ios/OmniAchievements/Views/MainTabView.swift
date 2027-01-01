import SwiftUI

enum MainSection: String, CaseIterable, Identifiable {
    case library
    case stats
    case settings

    var id: String { rawValue }
}

struct MainTabView: View {
    @EnvironmentObject var appState: AppState
    @ObservedObject var sync = SyncEngine.shared
    @Environment(\.horizontalSizeClass) var sizeClass

    @State private var selection: MainSection = .library
    @State private var showAddGame = false
    @State private var showSteamSync = false

    var body: some View {
        Group {
            if sizeClass == .regular {
                // iPadOS native NavigationSplitView Sidebar
                NavigationSplitView {
                    List(selection: Binding<MainSection?>(
                        get: { selection },
                        set: { if let value = $0 { selection = value } }
                    )) {
                        Section("OmniAchievements") {
                            Label(appState.t("Library", es: "Biblioteca"), systemImage: "gamecontroller.fill")
                                .tag(MainSection.library)
                            Label(appState.t("Statistics", es: "Estadísticas"), systemImage: "chart.bar.fill")
                                .tag(MainSection.stats)
                            Label(appState.t("Settings", es: "Ajustes"), systemImage: "gearshape.fill")
                                .tag(MainSection.settings)
                        }

                        Section("Quick Actions") {
                            Button { showAddGame = true } label: {
                                Label(appState.t("Add Game", es: "Añadir Juego"), systemImage: "plus.circle.fill")
                            }
                            Button { showSteamSync = true } label: {
                                Label(appState.t("Sync Steam", es: "Sincronizar Steam"), systemImage: "arrow.triangle.2.circlepath")
                            }
                        }

                        Section("Sync Status") {
                            Button {
                                Task { await appState.refreshLibraryAndSync() }
                            } label: {
                                SyncStatusPill(state: sync.state)
                            }
                        }
                    }
                    .navigationTitle(appState.activeProfile?.name ?? "Player")
                } detail: {
                    contentForSelection
                }
            } else {
                // iPhone native TabView
                TabView(selection: $selection) {
                    NavigationStack {
                        LibraryView(showAddGame: $showAddGame, showSteamSync: $showSteamSync)
                    }
                    .tabItem {
                        Label(appState.t("Library", es: "Biblioteca"), systemImage: "gamecontroller.fill")
                    }
                    .tag(MainSection.library)

                    NavigationStack {
                        StatisticsView()
                    }
                    .tabItem {
                        Label(appState.t("Stats", es: "Estadísticas"), systemImage: "chart.bar.fill")
                    }
                    .tag(MainSection.stats)

                    NavigationStack {
                        SettingsView()
                    }
                    .tabItem {
                        Label(appState.t("Settings", es: "Ajustes"), systemImage: "gearshape.fill")
                    }
                    .tag(MainSection.settings)
                }
            }
        }
        .sheet(isPresented: $showAddGame) {
            AddGameSheet()
        }
        .sheet(isPresented: $showSteamSync) {
            SteamSyncSheet()
        }
    }

    @ViewBuilder
    private var contentForSelection: some View {
        switch selection {
        case .library:
            NavigationStack { LibraryView(showAddGame: $showAddGame, showSteamSync: $showSteamSync) }
        case .stats:
            NavigationStack { StatisticsView() }
        case .settings:
            NavigationStack { SettingsView() }
        }
    }
}

struct SyncStatusPill: View {
    let state: SyncState

    private var color: Color {
        switch state {
        case .synced: return .green
        case .syncing: return .blue
        case .pending: return .orange
        case .offline: return .gray
        case .error: return .red
        }
    }

    var body: some View {
        HStack(spacing: 5) {
            Circle().fill(color).frame(width: 8, height: 8)
            Text(state.label).font(.caption.weight(.semibold))
        }
        .padding(.horizontal, 10)
        .padding(.vertical, 5)
        .background(color.opacity(0.14), in: Capsule())
    }
}
