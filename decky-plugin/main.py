"""
Thin Decky Loader shim forwarding all plugin RPC calls to the long-lived
Rust backend worker binary (`bin/omni-decky-backend`) over JSON-RPC stdio.
"""
import asyncio
import json
import os
import stat
import subprocess

PLUGIN_DIR = os.path.dirname(os.path.realpath(__file__))
BINARY_PATH = os.path.join(PLUGIN_DIR, "bin", "omni-decky-backend")


class Plugin:
    def __init__(self):
        self._proc = None
        self._lock = asyncio.Lock()

    def _ensure_worker(self):
        if self._proc is not None and self._proc.poll() is None:
            return self._proc

        if not os.path.exists(BINARY_PATH):
            raise FileNotFoundError(
                f"Rust backend binary missing at {BINARY_PATH}. Reinstall OmniAchievements-Decky.zip."
            )

        try:
            st = os.stat(BINARY_PATH)
            if not (st.st_mode & stat.S_IXUSR):
                os.chmod(BINARY_PATH, st.st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
        except Exception:
            pass

        self._proc = subprocess.Popen(
            [BINARY_PATH, PLUGIN_DIR],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            bufsize=1,
        )
        return self._proc

    async def _rpc(self, method: str, args: dict):
        async with self._lock:
            def _exchange():
                proc = self._ensure_worker()
                payload = json.dumps({"method": method, "args": args}) + "\n"
                proc.stdin.write(payload)
                proc.stdin.flush()
                line = proc.stdout.readline()
                if not line:
                    self._proc = None
                    return {"error": "Rust Decky backend worker exited unexpectedly"}
                return json.loads(line)

            try:
                return await asyncio.to_thread(_exchange)
            except Exception as exc:
                self._proc = None
                return {"error": str(exc)}

    def _normalize_args(self, positional_keys, args, kwargs):
        data = {}
        if len(args) == 1 and isinstance(args[0], dict):
            data.update(args[0])
        else:
            for idx, key in enumerate(positional_keys):
                if idx < len(args):
                    data[key] = args[idx]
        data.update(kwargs)
        return data

    async def configure(self, *args, **kwargs):
        return await self._rpc("configure", self._normalize_args(["server_url", "token"], args, kwargs))

    async def get_config(self, *args, **kwargs):
        return await self._rpc("get_config", {})

    async def check_connection(self, *args, **kwargs):
        return await self._rpc("check_connection", {})

    async def get_games(self, *args, **kwargs):
        return await self._rpc("get_games", {})

    async def get_links(self, *args, **kwargs):
        return await self._rpc("get_links", {})

    async def link_shortcut(self, *args, **kwargs):
        return await self._rpc("link_shortcut", self._normalize_args(["steam_shortcut_id", "game_id", "shortcut_name"], args, kwargs))

    async def unlink_shortcut(self, *args, **kwargs):
        return await self._rpc("unlink_shortcut", self._normalize_args(["link_id"], args, kwargs))

    async def get_achievements(self, *args, **kwargs):
        return await self._rpc("get_achievements", self._normalize_args(["shortcut_id", "title"], args, kwargs))

    async def toggle_achievement(self, *args, **kwargs):
        return await self._rpc("toggle_achievement", self._normalize_args(["achievement_id", "is_unlocked"], args, kwargs))

    async def match_game(self, *args, **kwargs):
        return await self._rpc("match_game", self._normalize_args(["shortcut_name"], args, kwargs))

    async def log_playtime(self, *args, **kwargs):
        return await self._rpc("log_playtime", self._normalize_args(["shortcut_id", "game_id", "minutes"], args, kwargs))

    async def detect_running_game(self, *args, **kwargs):
        return await self._rpc("detect_running_game", {})

    async def get_plugin_version(self, *args, **kwargs):
        return await self._rpc("get_plugin_version", {})

    async def check_for_updates(self, *args, **kwargs):
        return await self._rpc("check_for_updates", self._normalize_args(["source"], args, kwargs))

    async def apply_update(self, *args, **kwargs):
        return await self._rpc("apply_update", self._normalize_args(["source"], args, kwargs))

    async def _main(self):
        print("[OmniAchievements] Starting Rust Decky backend worker")
        try:
            self._ensure_worker()
        except Exception as exc:
            print(f"[OmniAchievements] Worker pre-start note: {exc}")

    async def _unload(self):
        if self._proc is not None and self._proc.poll() is None:
            try:
                self._proc.terminate()
                self._proc.wait(timeout=2)
            except Exception:
                self._proc.kill()
        self._proc = None
        print("[OmniAchievements] Rust Decky backend unloaded")
