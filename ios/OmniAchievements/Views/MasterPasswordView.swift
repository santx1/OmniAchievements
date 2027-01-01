import SwiftUI

struct MasterPasswordView: View {
    @EnvironmentObject var appState: AppState

    @State private var serverURL: String = APIClient.shared.serverURL
    @State private var masterPassword: String = ""
    @State private var isTesting = false
    @State private var isLoggingIn = false
    @State private var connectionMessage: String? = nil
    @State private var connectionOnline = false
    @State private var errorMessage: String? = nil

    var body: some View {
        NavigationStack {
            ZStack {
                AmbientShowcaseBackground()
                ScrollView {
                VStack(spacing: 24) {
                    VStack(spacing: 12) {
                        ZStack {
                            RoundedRectangle(cornerRadius: 20, style: .continuous)
                                .fill(LinearGradient(colors: [appState.accentColor, .cyan], startPoint: .topLeading, endPoint: .bottomTrailing))
                                .frame(width: 72, height: 72)
                                .shadow(color: appState.accentColor.opacity(0.4), radius: 16, y: 6)
                            Image(systemName: "trophy.fill")
                                .font(.system(size: 32, weight: .bold))
                                .foregroundStyle(.white)
                        }

                        Text("OmniAchievements")
                            .font(.largeTitle.bold())
                        Text("Native iOS & iPadOS Client • v1.0.0")
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                    }
                    .padding(.top, 28)

                    VStack(alignment: .leading, spacing: 14) {
                        Label("Server Connection", systemImage: "server.rack")
                            .font(.headline)

                        HStack(spacing: 8) {
                            TextField("http://192.168.1.100:3001", text: $serverURL)
                                .textInputAutocapitalization(.never)
                                .autocorrectionDisabled()
                                .keyboardType(.URL)
                                .padding(12)
                                .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 12))

                            Button {
                                Task { await testServer() }
                            } label: {
                                if isTesting {
                                    ProgressView().frame(width: 48)
                                } else {
                                    Text("Test").fontWeight(.semibold).frame(width: 48)
                                }
                            }
                            .buttonStyle(.bordered)
                        }

                        if let msg = connectionMessage {
                            HStack(spacing: 6) {
                                Image(systemName: connectionOnline ? "checkmark.circle.fill" : "xmark.octagon.fill")
                                Text(msg)
                            }
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(connectionOnline ? .green : .red)
                        }

                        Divider().padding(.vertical, 4)

                        Label("Master Server Password", systemImage: "lock.shield.fill")
                            .font(.headline)

                        SecureField("Enter master password...", text: $masterPassword)
                            .padding(12)
                            .background(Color(.secondarySystemBackground), in: RoundedRectangle(cornerRadius: 12))
                            .onSubmit {
                                Task { await login() }
                            }

                        if let err = errorMessage {
                            Text(err)
                                .font(.footnote.weight(.semibold))
                                .foregroundStyle(.red)
                        }

                        Button {
                            Task { await login() }
                        } label: {
                            HStack {
                                if isLoggingIn { ProgressView().tint(.white) }
                                Image(systemName: "arrow.right.circle.fill")
                                Text(isLoggingIn ? "Connecting..." : "Access Server")
                                    .fontWeight(.bold)
                            }
                            .frame(maxWidth: .infinity)
                            .padding(.vertical, 14)
                        }
                        .buttonStyle(.borderedProminent)
                        .disabled(isLoggingIn || serverURL.trimmingCharacters(in: .whitespaces).isEmpty)
                    }
                    .padding(20)
                    .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 20, style: .continuous))
                    .frame(maxWidth: 460)
                }
                .padding()
            }
            }
        }
    }

    private func normalizedURL() -> String {
        var u = serverURL.trimmingCharacters(in: .whitespacesAndNewlines)
        if !u.isEmpty && !u.hasPrefix("http://") && !u.hasPrefix("https://") {
            u = "http://\(u)"
        }
        return u.trimmingCharacters(in: CharacterSet(charactersIn: "/"))
    }

    private func testServer() async {
        let u = normalizedURL()
        serverURL = u
        APIClient.shared.serverURL = u
        isTesting = true
        defer { isTesting = false }

        let res = await APIClient.shared.testConnection()
        connectionOnline = res.online
        if res.online {
            connectionMessage = "Connected (v\(res.version ?? "1.0.0") • \(res.latencyMs)ms)"
            appState.hapticSuccess()
        } else {
            connectionMessage = "Server unreachable. Check IP, port, and Wi-Fi."
        }
    }

    private func login() async {
        let u = normalizedURL()
        guard !u.isEmpty else {
            errorMessage = "Enter your OmniAchievements server URL first."
            return
        }
        serverURL = u
        APIClient.shared.serverURL = u
        isLoggingIn = true
        errorMessage = nil
        defer { isLoggingIn = false }

        do {
            _ = try await APIClient.shared.masterLogin(password: masterPassword)
            appState.isMasterAuthenticated = true
            await appState.refreshProfiles()
            appState.hapticSuccess()
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}
