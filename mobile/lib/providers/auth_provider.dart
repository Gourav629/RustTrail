import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import '../core/config/app_config.dart';
import '../core/networking/api_client.dart';
import '../core/storage/local_cache.dart';
import '../services/api_service.dart';
import '../services/auth_service.dart';
import '../services/device_service.dart';

final secureStorageProvider = Provider<FlutterSecureStorage>(
  (ref) => const FlutterSecureStorage(),
);

final localCacheProvider = Provider<LocalCache>((ref) => LocalCache());

final apiBaseUrlProvider = StateProvider<String>(
  (ref) => AppConfig.defaultApiBaseUrl,
);

final Provider<ApiClient> apiClientProvider = Provider<ApiClient>((ref) {
  final storage = ref.watch(secureStorageProvider);
  final client = ApiClient(
    baseUrl: ref.read(apiBaseUrlProvider),
    storage: storage,
    onSessionExpired: () async {
      await ref.read(authProvider.notifier).forceSignOut();
    },
  );
  ref.listen<String>(apiBaseUrlProvider, (_, next) => client.updateBaseUrl(next));
  return client;
});

final Provider<AuthService> authServiceProvider = Provider<AuthService>(
  (ref) => AuthService(ref.watch(apiClientProvider)),
);

final deviceServiceProvider = Provider<DeviceService>(
  (ref) => DeviceService(ref.watch(apiClientProvider)),
);

final apiServiceProvider = Provider<ApiService>(
  (ref) => ApiService(ref.watch(apiClientProvider)),
);

class AuthState {
  const AuthState({
    this.isInitialized = false,
    this.isLoading = false,
    this.email,
    this.error,
  });

  final bool isInitialized;
  final bool isLoading;
  final String? email;
  final String? error;

  bool get isAuthenticated => email != null && email!.isNotEmpty;
}

class AuthNotifier extends StateNotifier<AuthState> {
  AuthNotifier(this._auth, this._storage, this._ref) : super(const AuthState()) {
    _restore();
  }

  final AuthService _auth;
  final FlutterSecureStorage _storage;
  final Ref _ref;

  Future<void> _restore() async {
    final savedUrl = await _storage.read(key: ApiClient.keyApiBaseUrl);
    if (savedUrl != null && savedUrl.isNotEmpty) {
      _ref.read(apiBaseUrlProvider.notifier).state = savedUrl;
    }
    final email = await _auth.savedEmail();
    state = AuthState(isInitialized: true, email: email);
  }

  Future<void> login(String email, String password) async {
    state = const AuthState(isInitialized: true, isLoading: true);
    try {
      final resolved = await _auth.login(email, password);
      state = AuthState(isInitialized: true, email: resolved);
    } catch (e) {
      state = AuthState(
        isInitialized: true,
        error: 'Login failed. Check email, password, and server URL.',
      );
    }
  }

  Future<void> register(String email, String password) async {
    state = const AuthState(isInitialized: true, isLoading: true);
    try {
      final resolved = await _auth.register(email, password);
      state = AuthState(isInitialized: true, email: resolved);
    } catch (e) {
      state = AuthState(
        isInitialized: true,
        error: 'Registration failed. Password must be 8+ chars and email unused.',
      );
    }
  }

  Future<void> logout() async {
    await _auth.logout();
    state = const AuthState(isInitialized: true);
  }

  Future<void> forceSignOut() async {
    await _storage.delete(key: ApiClient.keyAccessToken);
    await _storage.delete(key: ApiClient.keyRefreshToken);
    await _storage.delete(key: ApiClient.keyEmail);
    state = const AuthState(isInitialized: true, error: 'Session expired. Please sign in.');
  }

  Future<void> updateServerUrl(String url) async {
    final trimmed = url.trim();
    if (trimmed.isEmpty) return;
    await _storage.write(key: ApiClient.keyApiBaseUrl, value: trimmed);
    _ref.read(apiBaseUrlProvider.notifier).state = trimmed;
  }
}

final StateNotifierProvider<AuthNotifier, AuthState> authProvider =
    StateNotifierProvider<AuthNotifier, AuthState>(
  (ref) => AuthNotifier(
    ref.watch(authServiceProvider),
    ref.watch(secureStorageProvider),
    ref,
  ),
);
