import SwiftUI

struct AiArchitectSheet: View {
    @EnvironmentObject var appState: AppState
    @Environment(\.dismiss) var dismiss

    let game: Game
    let onApplied: () -> Void

    @State private var genre = "Action RPG"
    @State private var count = 15
    @State private var difficulty = "balanced"
    @State private var style = "canonical"
    @State private var replaceExisting = false
    @State private var isGenerating = false
    @State private var isApplying = false
    @State private var pack: AchievementPack? = nil

    var body: some View {
        NavigationStack {
            Form {
                Section("Configuration") {
                    TextField("Genre", text: $genre)
                    Stepper("Achievements: \(count)", value: $count, in: 5...40, step: 5)
                    Picker("Difficulty", selection: $difficulty) {
                        Text("Casual").tag("casual")
                        Text("Balanced").tag("balanced")
                        Text("Hardcore").tag("hardcore")
                    }
                    Picker("Style", selection: $style) {
                        Text("Canonical").tag("canonical")
                        Text("Witty").tag("witty")
                        Text("Speedrun").tag("speedrun")
                        Text("Lore").tag("lore")
                    }
                    Button {
                        Task { await generate() }
                    } label: {
                        HStack {
                            if isGenerating { ProgressView() }
                            Image(systemName: "sparkles")
                            Text(isGenerating ? "Generating..." : "Generate Achievement Pack").bold()
                        }
                        .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.borderedProminent)
                    .disabled(isGenerating)
                }

                if let p = pack {
                    Section("Preview (\(p.totalAchievements) • \(p.totalPoints) pts)") {
                        Toggle("Replace existing achievements", isOn: $replaceExisting)
                        ForEach(p.achievements) { ach in
                            VStack(alignment: .leading, spacing: 3) {
                                HStack {
                                    Text(ach.displayName).font(.subheadline.bold())
                                    Spacer()
                                    Text("\(ach.tier.uppercased()) • \(ach.points)pts")
                                        .font(.caption2.bold())
                                        .foregroundStyle(.secondary)
                                }
                                Text(ach.description).font(.caption).foregroundStyle(.secondary)
                            }
                        }
                    }
                }
            }
            .navigationTitle("AI Architect")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Close") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(isApplying ? "Applying..." : "Apply") {
                        Task { await apply() }
                    }
                    .disabled(pack == nil || isApplying)
                }
            }
        }
    }

    private func generate() async {
        isGenerating = true
        defer { isGenerating = false }
        do {
            pack = try await APIClient.shared.generateAiPack(
                gameTitle: game.title,
                platform: game.platform,
                genre: genre,
                count: count,
                difficulty: difficulty,
                style: style
            )
            appState.hapticSuccess()
        } catch {
            appState.showToast(error.localizedDescription, isError: true)
        }
    }

    private func apply() async {
        guard let p = pack else { return }
        isApplying = true
        defer { isApplying = false }
        do {
            try await APIClient.shared.applyAiPack(gameId: game.id, achievements: p.achievements, replaceExisting: replaceExisting)
            appState.hapticSuccess()
            appState.showToast("Applied \(p.totalAchievements) achievements!")
            onApplied()
            dismiss()
        } catch {
            appState.showToast(error.localizedDescription, isError: true)
        }
    }
}
