import SwiftUI

struct StatisticsView: View {
    @EnvironmentObject var appState: AppState
    @Environment(\.colorScheme) var scheme
    @State private var stats: StatsData? = nil
    @State private var isLoading = true

    private var cardBg: Color {
        scheme == .dark ? Color(hex: "#131b2e").opacity(0.92) : Color.white
    }

    var body: some View {
        ZStack {
            AmbientShowcaseBackground()

            ScrollView {
                if let data = stats {
                    VStack(alignment: .leading, spacing: 16) {
                        // Hero Trophy Showcase Card
                        HStack(spacing: 16) {
                            CircularProgressRing(
                                progress: Double(data.summary.completionPercentage) / 100.0,
                                isPlatinum: data.summary.completionPercentage == 100,
                                accent: appState.accentColor,
                                size: 78,
                                lineWidth: 7.5
                            )
                            VStack(alignment: .leading, spacing: 6) {
                                Text(appState.t("OVERALL COMPLETION", es: "COMPLETADO GLOBAL"))
                                    .font(.caption2.weight(.black))
                                    .tracking(0.8)
                                    .foregroundStyle(appState.accentColor)
                                Text("\(data.summary.totalUnlockedAchievements) / \(data.summary.totalAvailableAchievements)")
                                    .font(.title2.weight(.heavy))
                                Text(appState.t("\(data.summary.completed100) Platinum 100% games • \(String(format: "%.1f", data.summary.totalPlaytimeHours))h played", es: "\(data.summary.completed100) juegos al 100% • \(String(format: "%.1f", data.summary.totalPlaytimeHours))h jugadas"))
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                            }
                            Spacer()
                        }
                        .padding(16)
                        .background(cardBg, in: RoundedRectangle(cornerRadius: 20, style: .continuous))
                        .overlay(
                            RoundedRectangle(cornerRadius: 20, style: .continuous)
                                .stroke(appState.accentColor.opacity(0.35), lineWidth: 1.2)
                        )
                        .shadow(color: Color.black.opacity(scheme == .dark ? 0.3 : 0.07), radius: 12, y: 5)

                        LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 12) {
                            kpiCard(appState.t("Total Games", es: "Juegos"), value: "\(data.summary.totalGames)", sub: "\(data.summary.playing) " + appState.t("playing", es: "jugando"), icon: "gamecontroller.fill", color: appState.accentColor)
                            kpiCard(appState.t("Playtime", es: "Horas"), value: "\(String(format: "%.1f", data.summary.totalPlaytimeHours))h", sub: appState.t("All platforms", es: "Todas"), icon: "clock.fill", color: .cyan)
                            kpiCard(appState.t("Trophies", es: "Logros"), value: "\(data.summary.totalUnlockedAchievements)", sub: appState.t("unlocked", es: "desbloqueados"), icon: "trophy.fill", color: .green)
                            kpiCard(appState.t("100% Crowns", es: "Platinos"), value: "\(data.summary.completed100)", sub: "\(data.summary.completionPercentage)% " + appState.t("avg", es: "media"), icon: "crown.fill", color: Color(hex: "#eab308"))
                        }

                        // Backlog Breakdown
                        VStack(alignment: .leading, spacing: 10) {
                            Label(appState.t("Backlog Breakdown", es: "Estado de la Biblioteca"), systemImage: "chart.bar.xaxis")
                                .font(.headline)
                            let total = max(1, data.summary.totalGames)
                            statBar(appState.t("100% Completed", es: "100% Completado"), count: data.summary.completed100, total: total, color: Color(hex: "#eab308"))
                            statBar(appState.t("Finished", es: "Terminado"), count: data.summary.finished, total: total, color: .green)
                            statBar(appState.t("Playing", es: "Jugando"), count: data.summary.playing, total: total, color: appState.accentColor)
                            statBar(appState.t("Backlog", es: "Pendiente"), count: data.summary.unplayed, total: total, color: .gray)
                        }
                        .padding(16)
                        .background(cardBg, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
                        .overlay(RoundedRectangle(cornerRadius: 18, style: .continuous).stroke(Color.primary.opacity(0.07), lineWidth: 1))

                        // Platforms Breakdown
                        VStack(alignment: .leading, spacing: 10) {
                            Label(appState.t("Platform Distribution", es: "Distribución por Plataforma"), systemImage: "square.grid.2x2.fill")
                                .font(.headline)
                            let total = max(1, data.summary.totalGames)
                            ForEach(data.platforms) { p in
                                statBar(p.platform.uppercased(), count: p.count, total: total, color: appState.accentColor)
                            }
                        }
                        .padding(16)
                        .background(cardBg, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
                        .overlay(RoundedRectangle(cornerRadius: 18, style: .continuous).stroke(Color.primary.opacity(0.07), lineWidth: 1))

                        // 100% Hall of Fame
                        VStack(alignment: .leading, spacing: 10) {
                            Label(appState.t("100% Hall of Fame", es: "Salón de la Fama 100%"), systemImage: "crown.fill")
                                .font(.headline)
                                .foregroundStyle(Color(hex: "#eab308"))
                            if data.hallOfFame.isEmpty {
                                Text(appState.t("Complete 100% of achievements in a game to feature it here!", es: "¡Completa el 100% de un juego para mostrarlo aquí!"))
                                    .font(.caption).foregroundStyle(.secondary)
                            } else {
                                ForEach(data.hallOfFame) { g in
                                    HStack(spacing: 10) {
                                        Image(systemName: "crown.fill").foregroundStyle(Color(hex: "#eab308"))
                                        Text(g.title).font(.subheadline.bold())
                                        Spacer()
                                        Text("\(g.total_achievements) 🏆").font(.caption.bold()).foregroundStyle(.secondary)
                                    }
                                    .padding(10)
                                    .background(Color(hex: "#eab308").opacity(0.1), in: RoundedRectangle(cornerRadius: 12))
                                }
                            }
                        }
                        .padding(16)
                        .background(cardBg, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
                        .overlay(RoundedRectangle(cornerRadius: 18, style: .continuous).stroke(Color(hex: "#eab308").opacity(0.35), lineWidth: 1))

                        // Recent Unlocks
                        VStack(alignment: .leading, spacing: 10) {
                            Label(appState.t("Recent Unlocks", es: "Logros Recientes"), systemImage: "sparkles")
                                .font(.headline)
                            if data.recentAchievements.isEmpty {
                                Text(appState.t("No recent unlocks yet.", es: "Sin logros recientes todavía.")).font(.caption).foregroundStyle(.secondary)
                            } else {
                                ForEach(data.recentAchievements) { a in
                                    HStack(spacing: 10) {
                                        if let icon = a.icon_unlocked, icon.hasPrefix("http"), let url = URL(string: icon) {
                                            AsyncImage(url: url) { img in img.resizable().scaledToFill() } placeholder: { Color.gray.opacity(0.2) }
                                                .frame(width: 38, height: 38)
                                                .clipShape(RoundedRectangle(cornerRadius: 8))
                                        }
                                        VStack(alignment: .leading, spacing: 2) {
                                            Text(appState.lang == "es" && (a.display_name_es?.isEmpty == false) ? a.display_name_es! : a.display_name)
                                                .font(.subheadline.bold())
                                            Text(a.game_title).font(.caption).foregroundStyle(.secondary)
                                        }
                                        Spacer()
                                    }
                                    .padding(.vertical, 3)
                                }
                            }
                        }
                        .padding(16)
                        .background(cardBg, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
                        .overlay(RoundedRectangle(cornerRadius: 18, style: .continuous).stroke(Color.primary.opacity(0.07), lineWidth: 1))
                    }
                    .padding()
                } else if isLoading {
                    ProgressView().padding(48)
                } else {
                    Text(appState.t("No statistics available offline yet.", es: "Sin estadísticas disponibles aún.")).foregroundStyle(.secondary).padding(48)
                }
            }
        }
        .navigationTitle(appState.t("Statistics", es: "Estadísticas"))
        .refreshable { await loadStats() }
        .task { await loadStats() }
    }

    private func kpiCard(_ title: String, value: String, sub: String, icon: String, color: Color) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                Text(title.uppercased()).font(.caption2.weight(.bold)).foregroundStyle(.secondary)
                Spacer()
                Image(systemName: icon)
                    .font(.caption.bold())
                    .foregroundStyle(color)
                    .padding(6)
                    .background(color.opacity(0.16), in: Circle())
            }
            Text(value).font(.title.weight(.heavy)).foregroundStyle(.primary)
            Text(sub).font(.caption).foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(14)
        .background(cardBg, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
        .overlay(RoundedRectangle(cornerRadius: 18, style: .continuous).stroke(Color.primary.opacity(0.07), lineWidth: 1))
        .shadow(color: Color.black.opacity(scheme == .dark ? 0.25 : 0.05), radius: 8, y: 3)
    }

    private func statBar(_ label: String, count: Int, total: Int, color: Color) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text(label).font(.caption.weight(.semibold))
                Spacer()
                Text("\(count)").font(.caption.bold()).foregroundStyle(.secondary)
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
