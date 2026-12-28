import SwiftUI

struct StatisticsView: View {
    @EnvironmentObject var appState: AppState
    @State private var stats: StatsData? = nil
    @State private var isLoading = true

    var body: some View {
        ScrollView {
            if let data = stats {
                VStack(alignment: .leading, spacing: 18) {
                    LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 12) {
                        kpiCard("Total Games", value: "\(data.summary.totalGames)", sub: "\(data.summary.playing) playing", color: appState.accentColor)
                        kpiCard("Playtime", value: "\(String(format: "%.1f", data.summary.totalPlaytimeHours))h", sub: "All platforms", color: .cyan)
                        kpiCard("Trophies", value: "\(data.summary.totalUnlockedAchievements)", sub: "of \(data.summary.totalAvailableAchievements)", color: .green)
                        kpiCard("Completion", value: "\(data.summary.completionPercentage)%", sub: "\(data.summary.completed100) at 100%", color: .yellow)
                    }

                    // Backlog Breakdown
                    VStack(alignment: .leading, spacing: 10) {
                        Text(appState.t("Backlog Breakdown", es: "Estado de Biblioteca")).font(.headline)
                        let total = max(1, data.summary.totalGames)
                        statBar("100% Completed", count: data.summary.completed100, total: total, color: .yellow)
                        statBar("Finished", count: data.summary.finished, total: total, color: .green)
                        statBar("Playing", count: data.summary.playing, total: total, color: appState.accentColor)
                        statBar("Backlog", count: data.summary.unplayed, total: total, color: .gray)
                    }
                    .padding()
                    .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 16, style: .continuous))

                    // Platforms Breakdown
                    VStack(alignment: .leading, spacing: 10) {
                        Text(appState.t("Platform Distribution", es: "Plataformas")).font(.headline)
                        let total = max(1, data.summary.totalGames)
                        ForEach(data.platforms) { p in
                            statBar(p.platform.uppercased(), count: p.count, total: total, color: appState.accentColor)
                        }
                    }
                    .padding()
                    .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 16, style: .continuous))

                    // 100% Hall of Fame
                    VStack(alignment: .leading, spacing: 10) {
                        Label(appState.t("100% Hall of Fame", es: "Salón de la Fama 100%"), systemImage: "crown.fill")
                            .font(.headline)
                            .foregroundStyle(.yellow)
                        if data.hallOfFame.isEmpty {
                            Text("Complete 100% of achievements in a game to feature it here!")
                                .font(.caption).foregroundStyle(.secondary)
                        } else {
                            ForEach(data.hallOfFame) { g in
                                HStack {
                                    Text(g.title).font(.subheadline.bold())
                                    Spacer()
                                    Text("\(g.total_achievements) trophies").font(.caption).foregroundStyle(.secondary)
                                }
                                .padding(.vertical, 4)
                            }
                        }
                    }
                    .padding()
                    .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 16, style: .continuous))

                    // Recent Unlocks
                    VStack(alignment: .leading, spacing: 10) {
                        Text(appState.t("Recent Unlocks", es: "Logros Recientes")).font(.headline)
                        if data.recentAchievements.isEmpty {
                            Text("No recent unlocks yet.").font(.caption).foregroundStyle(.secondary)
                        } else {
                            ForEach(data.recentAchievements) { a in
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(a.display_name).font(.subheadline.bold())
                                    Text(a.game_title).font(.caption).foregroundStyle(.secondary)
                                }
                                .padding(.vertical, 3)
                            }
                        }
                    }
                    .padding()
                    .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 16, style: .continuous))
                }
                .padding()
            } else if isLoading {
                ProgressView().padding(48)
            } else {
                Text("No statistics available offline yet.").foregroundStyle(.secondary).padding(48)
            }
        }
        .navigationTitle(appState.t("Statistics", es: "Estadísticas"))
        .refreshable { await loadStats() }
        .task { await loadStats() }
    }

    private func kpiCard(_ title: String, value: String, sub: String, color: Color) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(title.uppercased()).font(.caption2.bold()).foregroundStyle(.secondary)
            Text(value).font(.title.bold()).foregroundStyle(color)
            Text(sub).font(.caption).foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding()
        .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 16, style: .continuous))
    }

    private func statBar(_ label: String, count: Int, total: Int, color: Color) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text(label).font(.caption.weight(.semibold))
                Spacer()
                Text("\(count)").font(.caption).foregroundStyle(.secondary)
            }
            ProgressView(value: Double(count), total: Double(total))
                .tint(color)
        }
    }

    private func loadStats() async {
        guard let pid = appState.activeProfile?.id else { return }
        stats = OfflineStore.shared.loadStats(profileId: pid)
        if let live = try? await APIClient.shared.getStats() {
            stats = live
            OfflineStore.shared.cacheStats(profileId: pid, stats: live)
        }
        isLoading = false
    }
}
