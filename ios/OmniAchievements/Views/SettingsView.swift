import SwiftUI
import UIKit

struct SettingsView: View {
    @EnvironmentObject var appState: AppState
    @ObservedObject var sync = SyncEngine.shared

    @State private var profileName = ""
    @State private var theme = "dark"
    @State private var accentHex = "#6366f1"
    @State private var lang = "en"
    @State private var newPin = ""
    @State private var steamId = ""
    @State private var vanityInput = ""
    @State private var retroUser = ""
    @State private var retroKey = ""

    @State private var deckyToken = ""
    @State private var newPlatName = ""
    @State private var newPlatColor = "#6366f1"

    @State private var famName = ""
    @State private var famSteamId = ""
    @State private var familyAccounts: [FamilyAccount] = []

    @State private var sysSettings: SystemSettings? = nil
    @State private var globalSteamKey = ""
    @State private var globalSgdbKey = ""
    @State private var globalGeminiKey = ""
    @State private var newMasterPw = ""

    private var oneLineDeckyCmd: String {
        let url = APIClient.shared.serverURL.isEmpty ? "http://<SERVER_IP>:3001" : APIClient.shared.serverURL
        let tok = deckyToken.isEmpty ? "<GENERATE_TOKEN_FIRST>" : deckyToken
        return "sudo mkdir -p ~/homebrew/settings/OmniAchievements ~/.config && echo '{\"server_url\":\"\(url)\",\"token\":\"\(tok)\"}' | sudo tee ~/homebrew/settings/OmniAchievements/config.json ~/.config/omni_achievements_decky.json >/dev/null && sudo systemctl restart plugin_loader.service"
    }

    var body: some View {
        Form {
            // 1. Offline Sync & Connection
            Section("Offline Storage & Cloud Sync") {
                HStack {
                    Text("Status")
                    Spacer()
                    SyncStatusPill(state: sync.state)
                }
                HStack {
                    Text("Server")
                    Spacer()
                    Text(APIClient.shared.serverURL).font(.caption).foregroundStyle(.secondary)
                }
                Button {
                    Task {
                        let ok = await appState.sync.syncNow()
                        await appState.refreshLibraryAndSync()
                        appState.showToast(ok ? "Synced with server!" : "Server unreachable (offline)", isError: !ok)
                    }
                } label: {
                    Label("Sync With Server Now", systemImage: "arrow.triangle.2.circlepath")
                }
                Button(role: .destructive) {
                    OfflineStore.shared.clearAll()
                    appState.showToast("Offline cache cleared")
                } label: {
                    Label("Clear Local Cache", systemImage: "trash")
                }
            }

            // 2. Profile & Appearance
            Section("Profile & Appearance") {
                TextField("Display Name", text: $profileName)
                Picker("Theme", selection: $theme) {
                    Text("OLED Dark").tag("dark")
                    Text("Crisp Light").tag("light")
                }
                Picker("Language", selection: $lang) {
                    Text("English").tag("en")
                    Text("Español").tag("es")
                }
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 12) {
                        ForEach(AccentPreset.all) { preset in
                            Button {
                                accentHex = preset.hex
                            } label: {
                                Circle()
                                    .fill(Color(hex: preset.hex))
                                    .frame(width: 30, height: 30)
                                    .overlay(Circle().stroke(Color.primary, lineWidth: accentHex == preset.hex ? 3 : 0))
                            }
                            .buttonStyle(.plain)
                        }
                    }.padding(.vertical, 4)
                }
                SecureField("New 6-Digit PIN (Optional)", text: $newPin).keyboardType(.numberPad)
                Button("Save Profile Settings") { Task { await saveProfile() } }
            }

            // 3. Steam Deck & Handhelds (Decky Plugin)
            Section("Steam Deck & Handhelds (Decky Plugin)") {
                Button("Generate 1-Year Pairing Token") {
                    Task { await generateDeckyToken() }
                }
                if !deckyToken.isEmpty {
                    Button {
                        UIPasteboard.general.string = oneLineDeckyCmd
                        appState.hapticSuccess()
                        appState.showToast("1-Line sudo pairing command copied!")
                    } label: {
                        Label("Copy 1-Line Setup Command (sudo)", systemImage: "doc.on.doc.fill")
                    }
                    Text(oneLineDeckyCmd)
                        .font(.system(.caption2, design: .monospaced))
                        .foregroundStyle(.secondary)
                        .textSelection(.enabled)
                }
            }

            // 4. Steam Web API & Family Sharing
            Section("Steam Web API & Family Sharing") {
                HStack {
                    TextField("Steam Vanity URL or Username", text: $vanityInput)
                        .textInputAutocapitalization(.never).autocorrectionDisabled()
                    Button("Resolve") {
                        Task {
                            do {
                                steamId = try await APIClient.shared.resolveSteamVanity(vanityInput)
                                appState.showToast("Resolved SteamID64!")
                            } catch { appState.showToast(error.localizedDescription, isError: true) }
                        }
                    }
                }
                TextField("SteamID64", text: $steamId).keyboardType(.numberPad)

                ForEach(familyAccounts) { fam in
                    HStack {
                        VStack(alignment: .leading) {
                            Text(fam.name).font(.subheadline.bold())
                            Text(fam.steamId).font(.caption2).foregroundStyle(.secondary)
                        }
                        Spacer()
                        Button(role: .destructive) {
                            familyAccounts.removeAll { $0.steamId == fam.steamId }
                        } label: { Image(systemName: "minus.circle.fill") }
                    }
                }

                HStack {
                    TextField("Family Name", text: $famName)
                    TextField("SteamID64", text: $famSteamId).keyboardType(.numberPad)
                    Button("Add") {
                        let sid = famSteamId.trimmingCharacters(in: .whitespaces)
                        guard !sid.isEmpty else { return }
                        familyAccounts.append(FamilyAccount(name: famName.isEmpty ? "Family" : famName, steamId: sid))
                        famName = ""; famSteamId = ""
                    }
                }

                Button("Save Steam & Family") { Task { await saveSteamAndFamily() } }
            }

            // 5. RetroAchievements
            Section("RetroAchievements") {
                TextField("Username", text: $retroUser).textInputAutocapitalization(.never).autocorrectionDisabled()
                SecureField("Web API Key", text: $retroKey)
                Button("Save RetroAchievements") { Task { await saveRetro() } }
            }

            // 6. Custom Platforms
            Section("Custom Platforms") {
                HStack {
                    TextField("New Platform (e.g. PS5, GBA)", text: $newPlatName)
                    Button("Add") {
                        Task {
                            guard !newPlatName.trimmingCharacters(in: .whitespaces).isEmpty else { return }
                            _ = try? await APIClient.shared.createPlatform(name: newPlatName, color: newPlatColor)
                            newPlatName = ""
                            await appState.refreshLibraryAndSync()
                            appState.showToast("Platform added!")
                        }
                    }
                }
                ForEach(appState.platforms) { p in
                    HStack {
                        Circle().fill(Color(hex: p.color)).frame(width: 10, height: 10)
                        Text(p.name)
                        Spacer()
                        Button(role: .destructive) {
                            Task {
                                try? await APIClient.shared.deletePlatform(id: p.id)
                                await appState.refreshLibraryAndSync()
                            }
                        } label: { Image(systemName: "trash") }
                    }
                }
            }

            // 7. Global Server Keys & Security
            Section("Server Keys & Master Password") {
                if let s = sysSettings {
                    Text("Steam: \(s.hasSteamApiKey ? s.steamApiKeyMasked : "Not set") • SGDB: \(s.hasSteamGridDbApiKey ? s.steamGridDbApiKeyMasked : "Not set") • Gemini: \(s.hasGeminiApiKey ? s.geminiApiKeyMasked : "Not set")")
                        .font(.caption2).foregroundStyle(.secondary)
                }
                SecureField("Global Steam API Key", text: $globalSteamKey)
                SecureField("SteamGridDB API Key", text: $globalSgdbKey)
                SecureField("Google Gemini API Key", text: $globalGeminiKey)
                SecureField("New Master Password (min 6 chars)", text: $newMasterPw)
                Button("Update Server Keys") { Task { await saveSystemKeys() } }
            }

            // 8. Backups & Session
            Section("Backups & Account") {
                Button("Create Server SQLite Snapshot Now") {
                    Task {
                        do {
                            let msg = try await APIClient.shared.triggerBackupSnapshot()
                            appState.showToast(msg)
                        } catch { appState.showToast(error.localizedDescription, isError: true) }
                    }
                }
                Button("Copy Full JSON Backup") {
                    Task {
                        if let raw = try? await APIClient.shared.exportBackupJSON() {
                            UIPasteboard.general.string = raw
                            appState.showToast("Full backup JSON copied to clipboard!")
                        }
                    }
                }
                Button("Switch Household Profile") { appState.switchProfile() }
                Button("Lock Server Gateway", role: .destructive) { appState.lockServer() }
            }
        }
        .navigationTitle(appState.t("Settings", es: "Ajustes"))
        .task {
            hydrate()
            sysSettings = try? await APIClient.shared.getSystemSettings()
        }
    }

    private func hydrate() {
        guard let p = appState.activeProfile else { return }
        profileName = p.name
        theme = p.effectiveTheme
        accentHex = p.effectiveAccent
        lang = p.effectiveLang
        steamId = p.steam_id ?? ""
        retroUser = p.retro_username ?? ""
        familyAccounts = p.parsedFamilyAccounts
    }

    private func saveProfile() async {
        guard let pid = appState.activeProfile?.id else { return }
        var body: [String: Any] = [
            "name": profileName,
            "theme": theme,
            "accent_color": accentHex,
            "language": lang
        ]
        if !newPin.trimmingCharacters(in: .whitespaces).isEmpty {
            body["pin"] = newPin.trimmingCharacters(in: .whitespaces)
        }
        do {
            let updated = try await APIClient.shared.updateProfile(id: pid, body: body)
            appState.activeProfile = updated
            newPin = ""
            appState.hapticSuccess()
            appState.showToast("Profile updated!")
        } catch { appState.showToast(error.localizedDescription, isError: true) }
    }

    private func generateDeckyToken() async {
        guard let pid = appState.activeProfile?.id else { return }
        do {
            deckyToken = try await APIClient.shared.generateDeckyToken(profileId: pid)
            appState.hapticSuccess()
            appState.showToast("Decky pairing token generated!")
        } catch { appState.showToast(error.localizedDescription, isError: true) }
    }

    private func saveSteamAndFamily() async {
        guard let pid = appState.activeProfile?.id else { return }
        let famData = (try? JSONEncoder().encode(familyAccounts)).flatMap { String(data: $0, encoding: .utf8) } ?? "[]"
        do {
            let updated = try await APIClient.shared.updateProfile(id: pid, body: [
                "steam_id": steamId,
                "family_steam_ids": famData
            ])
            appState.activeProfile = updated
            appState.showToast("Steam settings saved!")
        } catch { appState.showToast(error.localizedDescription, isError: true) }
    }

    private func saveRetro() async {
        guard let pid = appState.activeProfile?.id else { return }
        var body: [String: Any] = ["retro_username": retroUser]
        if !retroKey.isEmpty { body["retro_api_key"] = retroKey }
        do {
            let updated = try await APIClient.shared.updateProfile(id: pid, body: body)
            appState.activeProfile = updated
            retroKey = ""
            appState.showToast("RetroAchievements saved!")
        } catch { appState.showToast(error.localizedDescription, isError: true) }
    }

    private func saveSystemKeys() async {
        var body: [String: Any] = [:]
        if newMasterPw.count >= 6 { body["masterPassword"] = newMasterPw }
        if !globalSteamKey.isEmpty { body["steamApiKey"] = globalSteamKey }
        if !globalSgdbKey.isEmpty { body["steamGridDbApiKey"] = globalSgdbKey }
        if !globalGeminiKey.isEmpty { body["geminiApiKey"] = globalGeminiKey }
        do {
            try await APIClient.shared.updateSystemSettings(body)
            newMasterPw = ""; globalSteamKey = ""; globalSgdbKey = ""; globalGeminiKey = ""
            sysSettings = try? await APIClient.shared.getSystemSettings()
            appState.showToast("Server configuration saved!")
        } catch { appState.showToast(error.localizedDescription, isError: true) }
    }
}
