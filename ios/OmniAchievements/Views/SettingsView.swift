import SwiftUI
import UIKit

struct SettingsView: View {
    @EnvironmentObject var appState: AppState
    @ObservedObject var sync = SyncEngine.shared

    @State private var profileName = ""
    @State private var theme = "system"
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
        let url = APIClient.shared.serverURL.isEmpty ? "http://<SERVER_IP>:3002" : APIClient.shared.serverURL
        let tok = deckyToken.isEmpty ? "<GENERATE_TOKEN_FIRST>" : deckyToken
        return "sudo mkdir -p ~/homebrew/settings/OmniAchievements ~/.config && echo '{\"server_url\":\"\(url)\",\"token\":\"\(tok)\"}' | sudo tee ~/homebrew/settings/OmniAchievements/config.json ~/.config/omni_achievements_decky.json >/dev/null && sudo systemctl restart plugin_loader.service"
    }

    var body: some View {
        Form {
            // 1. Offline Sync & Connection
            Section(appState.t("Offline Storage & Cloud Sync", es: "Almacenamiento y Sincronización")) {
                HStack {
                    Text(appState.t("Status", es: "Estado"))
                    Spacer()
                    SyncStatusPill(state: sync.state)
                }
                HStack {
                    Text(appState.t("Server", es: "Servidor"))
                    Spacer()
                    Text(APIClient.shared.serverURL).font(.caption).foregroundStyle(.secondary)
                }
                Button {
                    Task {
                        let ok = await appState.sync.syncNow()
                        await appState.refreshLibraryAndSync()
                        appState.showToast(ok ? appState.t("Synced with server!", es: "¡Sincronizado!") : appState.t("Server unreachable (offline)", es: "Servidor sin conexión"), isError: !ok)
                    }
                } label: {
                    Label(appState.t("Sync With Server Now", es: "Sincronizar Ahora"), systemImage: "arrow.triangle.2.circlepath")
                }
                Button(role: .destructive) {
                    OfflineStore.shared.clearAll()
                    appState.showToast(appState.t("Offline cache cleared", es: "Caché local borrada"))
                } label: {
                    Label(appState.t("Clear Local Cache", es: "Borrar Caché Local"), systemImage: "trash")
                }
            }

            // 2. Profile & Appearance (Instant live theme, accent & language!)
            Section(appState.t("Profile & Appearance", es: "Perfil y Apariencia")) {
                TextField(appState.t("Display Name", es: "Nombre"), text: $profileName)

                VStack(alignment: .leading, spacing: 8) {
                    Text(appState.t("Appearance", es: "Tema"))
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                    Picker(appState.t("Appearance", es: "Tema"), selection: $theme) {
                        Label(appState.t("System", es: "Sistema"), systemImage: "iphone").tag("system")
                        Label(appState.t("Light", es: "Claro"), systemImage: "sun.max.fill").tag("light")
                        Label(appState.t("Dark", es: "Oscuro"), systemImage: "moon.fill").tag("dark")
                    }
                    .pickerStyle(.segmented)
                    .onChange(of: theme) { newVal in
                        guard newVal != appState.themePreference else { return }
                        appState.themePreference = newVal
                        appState.hapticImpact(.light)
                        Task { await quickPersistAppearance() }
                    }
                }
                .padding(.vertical, 4)

                Picker(appState.t("Language", es: "Idioma"), selection: $lang) {
                    Text("English").tag("en")
                    Text("Español").tag("es")
                }
                .onChange(of: lang) { newVal in
                    guard newVal != appState.langPreference else { return }
                    appState.langPreference = newVal
                    Task { await quickPersistAppearance() }
                }

                VStack(alignment: .leading, spacing: 6) {
                    Text(appState.t("Accent Color", es: "Color de Acento"))
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                    ScrollView(.horizontal, showsIndicators: false) {
                        HStack(spacing: 12) {
                            ForEach(AccentPreset.all) { preset in
                                Button {
                                    accentHex = preset.hex
                                    appState.accentHexPreference = preset.hex
                                    appState.hapticImpact(.light)
                                    Task { await quickPersistAppearance() }
                                } label: {
                                    Circle()
                                        .fill(Color(hex: preset.hex))
                                        .frame(width: 32, height: 32)
                                        .overlay(Circle().stroke(Color.primary, lineWidth: accentHex == preset.hex ? 3 : 0))
                                }
                                .buttonStyle(.plain)
                            }
                        }.padding(.vertical, 4)
                    }
                }

                SecureField(appState.t("New 6-Digit PIN (Optional)", es: "Nuevo PIN de 6 dígitos (Opcional)"), text: $newPin)
                    .keyboardType(.numberPad)

                Button(appState.t("Save Profile Settings", es: "Guardar Ajustes de Perfil")) {
                    Task { await saveProfile() }
                }
            }

            // 3. Steam Deck & Handhelds (Decky Plugin)
            Section(appState.t("Steam Deck & Handhelds (Decky Plugin)", es: "Steam Deck y Handhelds (Decky)")) {
                Button(appState.t("Generate 1-Year Pairing Token", es: "Generar Token de Emparejamiento (1 Año)")) {
                    Task { await generateDeckyToken() }
                }
                if !deckyToken.isEmpty {
                    Button {
                        UIPasteboard.general.string = oneLineDeckyCmd
                        appState.hapticSuccess()
                        appState.showToast(appState.t("1-Line sudo pairing command copied!", es: "¡Comando sudo copiado!"))
                    } label: {
                        Label(appState.t("Copy 1-Line Setup Command (sudo)", es: "Copiar Comando 1-Línea (sudo)"), systemImage: "doc.on.doc.fill")
                    }
                    Text(oneLineDeckyCmd)
                        .font(.system(.caption2, design: .monospaced))
                        .foregroundStyle(.secondary)
                        .textSelection(.enabled)
                }
            }

            // 4. Steam Web API & Family Sharing
            Section(appState.t("Steam Web API & Family Sharing", es: "Steam Web API y Familia")) {
                HStack {
                    TextField(appState.t("Steam Vanity URL or Username", es: "Usuario o URL de Steam"), text: $vanityInput)
                        .textInputAutocapitalization(.never).autocorrectionDisabled()
                    Button(appState.t("Resolve", es: "Resolver")) {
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
                    TextField(appState.t("Family Name", es: "Nombre"), text: $famName)
                    TextField("SteamID64", text: $famSteamId).keyboardType(.numberPad)
                    Button(appState.t("Add", es: "Añadir")) {
                        let sid = famSteamId.trimmingCharacters(in: .whitespaces)
                        guard !sid.isEmpty else { return }
                        familyAccounts.append(FamilyAccount(name: famName.isEmpty ? "Family" : famName, steamId: sid))
                        famName = ""; famSteamId = ""
                    }
                }

                Button(appState.t("Save Steam & Family", es: "Guardar Steam y Familia")) { Task { await saveSteamAndFamily() } }
            }

            // 5. RetroAchievements
            Section("RetroAchievements") {
                TextField(appState.t("Username", es: "Usuario"), text: $retroUser).textInputAutocapitalization(.never).autocorrectionDisabled()
                SecureField("Web API Key", text: $retroKey)
                Button(appState.t("Save RetroAchievements", es: "Guardar RetroAchievements")) { Task { await saveRetro() } }
            }

            // 6. Custom Platforms
            Section(appState.t("Custom Platforms", es: "Plataformas Personalizadas")) {
                HStack {
                    TextField(appState.t("New Platform (e.g. PS5, GBA)", es: "Nueva Plataforma (ej. PS5, GBA)"), text: $newPlatName)
                    Button(appState.t("Add", es: "Añadir")) {
                        Task {
                            guard !newPlatName.trimmingCharacters(in: .whitespaces).isEmpty else { return }
                            _ = try? await APIClient.shared.createPlatform(name: newPlatName, color: newPlatColor)
                            newPlatName = ""
                            await appState.refreshLibraryAndSync()
                            appState.showToast(appState.t("Platform added!", es: "¡Plataforma añadida!"))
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
            Section(appState.t("Server Keys & Master Password", es: "Claves del Servidor y Contraseña")) {
                if let s = sysSettings {
                    Text("Steam: \(s.hasSteamApiKey ? s.steamApiKeyMasked : "Not set") • SGDB: \(s.hasSteamGridDbApiKey ? s.steamGridDbApiKeyMasked : "Not set") • Gemini: \(s.hasGeminiApiKey ? s.geminiApiKeyMasked : "Not set")")
                        .font(.caption2).foregroundStyle(.secondary)
                }
                SecureField("Global Steam API Key", text: $globalSteamKey)
                SecureField("SteamGridDB API Key", text: $globalSgdbKey)
                SecureField("Google Gemini API Key", text: $globalGeminiKey)
                SecureField(appState.t("New Master Password (min 6 chars)", es: "Nueva Contraseña Maestra (mín. 6)"), text: $newMasterPw)
                Button(appState.t("Update Server Keys", es: "Actualizar Claves")) { Task { await saveSystemKeys() } }
            }

            // 8. Backups & Session
            Section(appState.t("Backups & Account", es: "Copias de Seguridad y Cuenta")) {
                Button(appState.t("Create Server SQLite Snapshot Now", es: "Crear Copia SQLite Ahora")) {
                    Task {
                        do {
                            let msg = try await APIClient.shared.triggerBackupSnapshot()
                            appState.showToast(msg)
                        } catch { appState.showToast(error.localizedDescription, isError: true) }
                    }
                }
                Button(appState.t("Copy Full JSON Backup", es: "Copiar Backup JSON Completo")) {
                    Task {
                        if let raw = try? await APIClient.shared.exportBackupJSON() {
                            UIPasteboard.general.string = raw
                            appState.showToast(appState.t("Backup JSON copied!", es: "¡Backup JSON copiado!"))
                        }
                    }
                }
                Button(appState.t("Switch Household Profile", es: "Cambiar de Perfil")) { appState.switchProfile() }
                Button(appState.t("Lock Server Gateway", es: "Bloquear Servidor"), role: .destructive) { appState.lockServer() }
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
        theme = appState.themePreference
        accentHex = appState.accentHexPreference
        lang = appState.langPreference
        steamId = p.steam_id ?? ""
        retroUser = p.retro_username ?? ""
        familyAccounts = p.parsedFamilyAccounts
    }

    private func quickPersistAppearance() async {
        guard let pid = appState.activeProfile?.id else { return }
        if let updated = try? await APIClient.shared.updateProfile(id: pid, body: [
            "theme": theme,
            "accent_color": accentHex,
            "language": lang
        ]) {
            appState.activeProfile = updated
        }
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
            appState.showToast(appState.t("Profile updated!", es: "¡Perfil actualizado!"))
        } catch { appState.showToast(error.localizedDescription, isError: true) }
    }

    private func generateDeckyToken() async {
        guard let pid = appState.activeProfile?.id else { return }
        do {
            deckyToken = try await APIClient.shared.generateDeckyToken(profileId: pid)
            appState.hapticSuccess()
            appState.showToast(appState.t("Decky pairing token generated!", es: "¡Token generado!"))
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
            appState.showToast(appState.t("Steam settings saved!", es: "¡Ajustes de Steam guardados!"))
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
            appState.showToast(appState.t("RetroAchievements saved!", es: "¡RetroAchievements guardado!"))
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
            appState.showToast(appState.t("Server configuration saved!", es: "¡Configuración guardada!"))
        } catch { appState.showToast(error.localizedDescription, isError: true) }
    }
}
