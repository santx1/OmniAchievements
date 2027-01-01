import SwiftUI

struct ProfileSelectorView: View {
    @EnvironmentObject var appState: AppState

    @State private var selectedProfile: Profile? = nil
    @State private var showCreateSheet = false

    private let columns = [GridItem(.adaptive(minimum: 140), spacing: 16)]

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(spacing: 24) {
                    VStack(spacing: 6) {
                        Text(appState.t("Who is playing?", es: "¿Quién está jugando?"))
                            .font(.largeTitle.bold())
                        Text(appState.t("Select your profile to load your library & trophies", es: "Selecciona tu perfil para cargar tu biblioteca y logros"))
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                            .multilineTextAlignment(.center)
                    }
                    .padding(.top, 24)

                    LazyVGrid(columns: columns, spacing: 16) {
                        ForEach(appState.profiles) { profile in
                            Button {
                                appState.hapticImpact(.light)
                                selectedProfile = profile
                            } label: {
                                VStack(spacing: 12) {
                                    ProfileAvatarView(avatar: profile.avatar, accentHex: profile.effectiveAccent, size: 76)
                                    Text(profile.name)
                                        .font(.headline)
                                        .foregroundStyle(.primary)
                                        .lineLimit(1)
                                    Label("6-Digit PIN", systemImage: "lock.fill")
                                        .font(.caption2)
                                        .foregroundStyle(.secondary)
                                }
                                .frame(maxWidth: .infinity)
                                .padding(.vertical, 20)
                                .padding(.horizontal, 12)
                                .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 20, style: .continuous))
                                .overlay(
                                    RoundedRectangle(cornerRadius: 20, style: .continuous)
                                        .stroke(Color(hex: profile.effectiveAccent).opacity(0.35), lineWidth: 1)
                                )
                            }
                            .buttonStyle(.plain)
                        }

                        Button {
                            showCreateSheet = true
                        } label: {
                            VStack(spacing: 12) {
                                ZStack {
                                    RoundedRectangle(cornerRadius: 22, style: .continuous)
                                        .strokeBorder(style: StrokeStyle(lineWidth: 2, dash: [6]))
                                        .foregroundStyle(.secondary)
                                        .frame(width: 76, height: 76)
                                    Image(systemName: "plus")
                                        .font(.title.weight(.semibold))
                                        .foregroundStyle(.secondary)
                                }
                                Text(appState.t("New Profile", es: "Nuevo Perfil"))
                                    .font(.headline)
                                    .foregroundStyle(.primary)
                                Text(" ")
                                    .font(.caption2)
                            }
                            .frame(maxWidth: .infinity)
                            .padding(.vertical, 20)
                            .padding(.horizontal, 12)
                            .background(.ultraThinMaterial, in: RoundedRectangle(cornerRadius: 20, style: .continuous))
                        }
                        .buttonStyle(.plain)
                    }
                    .frame(maxWidth: 720)
                }
                .padding()
            }
            .toolbar {
                ToolbarItem(placement: .navigationBarTrailing) {
                    Button {
                        appState.lockServer()
                    } label: {
                        Label("Lock", systemImage: "lock.fill")
                    }
                }
            }
            .sheet(item: $selectedProfile) { profile in
                PinPadSheet(profile: profile)
            }
            .sheet(isPresented: $showCreateSheet) {
                CreateProfileSheet()
            }
        }
    }
}

struct ProfileAvatarView: View {
    let avatar: String
    let accentHex: String
    let size: CGFloat

    var body: some View {
        if avatar.hasPrefix("http"), let url = URL(string: avatar) {
            AsyncImage(url: url) { image in
                image.resizable().scaledToFill()
            } placeholder: {
                fallbackView
            }
            .frame(width: size, height: size)
            .clipShape(RoundedRectangle(cornerRadius: size * 0.3, style: .continuous))
        } else {
            fallbackView
        }
    }

    private var fallbackView: some View {
        ZStack {
            RoundedRectangle(cornerRadius: size * 0.3, style: .continuous)
                .fill(Color(hex: accentHex).opacity(0.22))
            Image(systemName: "person.fill")
                .font(.system(size: size * 0.44, weight: .semibold))
                .foregroundStyle(Color(hex: accentHex))
        }
        .frame(width: size, height: size)
    }
}

struct PinPadSheet: View {
    @EnvironmentObject var appState: AppState
    @Environment(\.dismiss) var dismiss

    let profile: Profile

    @State private var pin: String = ""
    @State private var errorMsg: String? = nil
    @State private var isVerifying = false

    private let keys = [
        ["1", "2", "3"],
        ["4", "5", "6"],
        ["7", "8", "9"],
        ["CLR", "0", "⌫"]
    ]

    var body: some View {
        NavigationStack {
            VStack(spacing: 22) {
                ProfileAvatarView(avatar: profile.avatar, accentHex: profile.effectiveAccent, size: 72)
                Text(profile.name).font(.title2.bold())
                Text(appState.t("Enter your 6-digit security PIN", es: "Introduce tu PIN de 6 dígitos"))
                    .font(.subheadline)
                    .foregroundStyle(.secondary)

                HStack(spacing: 14) {
                    ForEach(0..<6, id: \.self) { idx in
                        Circle()
                            .fill(pin.count > idx ? Color(hex: profile.effectiveAccent) : Color.clear)
                            .overlay(Circle().stroke(Color.secondary.opacity(0.5), lineWidth: 2))
                            .frame(width: 15, height: 15)
                            .scaleEffect(pin.count > idx ? 1.15 : 1.0)
                            .animation(.spring(response: 0.2), value: pin.count)
                    }
                }
                .padding(.vertical, 6)

                if let err = errorMsg {
                    Text(err).font(.footnote.weight(.semibold)).foregroundStyle(.red)
                }

                VStack(spacing: 12) {
                    ForEach(keys, id: \.self) { row in
                        HStack(spacing: 16) {
                            ForEach(row, id: \.self) { key in
                                Button {
                                    handleKey(key)
                                } label: {
                                    Text(key)
                                        .font(key.count > 1 ? .subheadline.bold() : .title2.bold())
                                        .frame(width: 72, height: 56)
                                        .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 16, style: .continuous))
                                }
                                .buttonStyle(.plain)
                                .disabled(isVerifying)
                            }
                        }
                    }
                }

                if isVerifying {
                    ProgressView().padding(.top, 4)
                } else {
                    Text("Default Player One PIN: 000000")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }

                Spacer()
            }
            .padding()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }
                }
            }
        }
    }

    private func handleKey(_ key: String) {
        appState.hapticImpact(.light)
        errorMsg = nil
        if key == "CLR" {
            pin = ""
        } else if key == "⌫" {
            if !pin.isEmpty { pin.removeLast() }
        } else if pin.count < 6 {
            pin.append(key)
            if pin.count == 6 {
                Task { await verify() }
            }
        }
    }

    private func verify() async {
        isVerifying = true
        defer { isVerifying = false }

        do {
            let (token, verified) = try await APIClient.shared.verifyPin(profileId: profile.id, pin: pin)
            await appState.activateProfile(verified, token: token)
            dismiss()
        } catch {
            // Allow offline login if server unreachable and profile is cached
            let health = await APIClient.shared.testConnection()
            if !health.online {
                await appState.activateProfile(profile, token: APIClient.shared.profileToken ?? "")
                appState.showToast("Opened offline cached profile", isError: false)
                dismiss()
                return
            }
            errorMsg = error.localizedDescription
            pin = ""
        }
    }
}

struct CreateProfileSheet: View {
    @EnvironmentObject var appState: AppState
    @Environment(\.dismiss) var dismiss

    @State private var name = ""
    @State private var pin = ""
    @State private var selectedAccent = "#6366f1"
    @State private var customAvatarURL = ""
    @State private var isCreating = false

    var body: some View {
        NavigationStack {
            Form {
                Section("Profile Info") {
                    TextField("Name (e.g. Santi, Alex)", text: $name)
                    SecureField("6-Digit PIN (e.g. 123456)", text: $pin)
                        .keyboardType(.numberPad)
                    TextField("Custom Avatar URL (Optional)", text: $customAvatarURL)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                }

                Section("Accent Color") {
                    LazyVGrid(columns: [GridItem(.adaptive(minimum: 42))], spacing: 12) {
                        ForEach(AccentPreset.all) { preset in
                            Button {
                                selectedAccent = preset.hex
                            } label: {
                                Circle()
                                    .fill(Color(hex: preset.hex))
                                    .frame(width: 34, height: 34)
                                    .overlay(
                                        Circle().stroke(Color.primary, lineWidth: selectedAccent == preset.hex ? 3 : 0)
                                    )
                            }
                            .buttonStyle(.plain)
                        }
                    }
                    .padding(.vertical, 6)
                }
            }
            .navigationTitle("Create Profile")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(isCreating ? "Saving..." : "Create") {
                        Task { await create() }
                    }
                    .disabled(isCreating || name.trimmingCharacters(in: .whitespaces).isEmpty || pin.count != 6)
                }
            }
        }
    }

    private func create() async {
        isCreating = true
        defer { isCreating = false }
        do {
            _ = try await APIClient.shared.createProfile([
                "name": name.trimmingCharacters(in: .whitespaces),
                "pin": pin,
                "avatar": customAvatarURL.trimmingCharacters(in: .whitespaces),
                "accent_color": selectedAccent,
                "theme": "system",
                "language": appState.lang
            ])
            await appState.refreshProfiles()
            appState.showToast("Profile created!")
            dismiss()
        } catch {
            appState.showToast(error.localizedDescription, isError: true)
        }
    }
}
