import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  AlertCircle,
  Gamepad2,
  KeyRound,
  Layers,
  LogIn,
  RefreshCw,
  Search,
  Settings,
  Trash2,
  User,
} from "lucide-react";
import type { DropsReport, GameDrop, PublicConfig, SortMode } from "./types";

function buildCoverSources(appId: number, initialUrl: string) {
  const candidates = [
    { url: initialUrl, contain: false },
    {
      url: `https://steamcdn-a.akamaihd.net/steam/apps/${appId}/library_600x900.jpg`,
      contain: false,
    },
    {
      url: `https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/${appId}/library_600x900.jpg`,
      contain: false,
    },
    {
      url: `https://cdn.cloudflare.steamstatic.com/steam/apps/${appId}/header.jpg`,
      contain: true,
    },
    {
      url: `https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/${appId}/header.jpg`,
      contain: true,
    },
  ];

  // dont waste time retrying the exact same url twice
  const seen = new Set<string>();
  return candidates.filter((item) => {
    if (!item.url || seen.has(item.url)) return false;
    seen.add(item.url);
    return true;
  });
}

function GameCover({
  appId,
  name,
  initialUrl,
}: {
  appId: number;
  name: string;
  initialUrl: string;
}) {
  const sources = useMemo(
    () => buildCoverSources(appId, initialUrl),
    [appId, initialUrl]
  );
  const [step, setStep] = useState(0);

  useEffect(() => {
    setStep(0);
  }, [appId, initialUrl]);

  const current = sources[step];

  // gave up on every cdn? just slap the bold game title dead center
  if (!current || step >= sources.length) {
    return (
      <div className="cover-fallback" aria-label={name}>
        <span>{name}</span>
      </div>
    );
  }

  return (
    <img
      className={current.contain ? "cover cover-contain" : "cover"}
      src={current.url}
      alt=""
      loading="lazy"
      onLoad={(e) => {
        if (e.currentTarget.naturalWidth === 0) {
          setStep((s) => s + 1);
        }
      }}
      onError={() => setStep((s) => s + 1)}
    />
  );
}

export default function App() {
  const [config, setConfig] = useState<PublicConfig>({
    has_steam_cookie: false,
    has_steamgriddb_key: false,
    avatar_url: null,
    persona_name: null,
  });
  const [avatarBroken, setAvatarBroken] = useState(false);
  const [report, setReport] = useState<DropsReport | null>(null);
  const [query, setQuery] = useState("");
  const [sortMode, setSortMode] = useState<SortMode>("drops");
  const [loading, setLoading] = useState(false);
  const [loginBusy, setLoginBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const [settingsOpen, setSettingsOpen] = useState(false);
  const [cookieInput, setCookieInput] = useState("");
  const [gridKeyInput, setGridKeyInput] = useState("");
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    invoke<PublicConfig>("get_config")
      .then((cfg) => {
        setConfig(cfg);
        setAvatarBroken(false);
        if (cfg.has_steam_cookie) {
          void refreshDrops();
        }
      })
      .catch(() => {
        setError("could not read local config");
      });

    // wait for the popup steam login window to grab the cookie and vanish
    const unlisten = listen("steam-login-success", () => {
      setLoginBusy(false);
      setConfig((prev) => ({ ...prev, has_steam_cookie: true }));
      setSettingsOpen(false);
      void refreshDrops();
    });

    return () => {
      void unlisten.then((fn) => fn());
    };
  }, []);

  async function refreshDrops() {
    setLoading(true);
    setError(null);
    try {
      const data = await invoke<DropsReport>("fetch_drops");
      setReport(data);
      if (data.avatar_url || data.persona_name) {
        setAvatarBroken(false);
        setConfig((prev) => ({
          ...prev,
          avatar_url: data.avatar_url ?? prev.avatar_url,
          persona_name: data.persona_name ?? prev.persona_name,
        }));
      }
    } catch (err) {
      setError(typeof err === "string" ? err : "failed to load card drops");
    } finally {
      setLoading(false);
    }
  }

  async function handleSteamLogin() {
    setLoginBusy(true);
    setError(null);
    try {
      await invoke("open_steam_login");
    } catch (err) {
      setLoginBusy(false);
      setError(typeof err === "string" ? err : "could not open steam login");
    }
  }

  async function handleSaveSettings(e: React.FormEvent) {
    e.preventDefault();
    setSaving(true);
    setError(null);
    try {
      const updated = await invoke<PublicConfig>("save_settings", {
        steamCookie: cookieInput,
        steamgriddbApiKey: gridKeyInput,
      });
      setConfig(updated);
      setCookieInput("");
      setSettingsOpen(false);
      if (updated.has_steam_cookie) {
        await refreshDrops();
      }
    } catch (err) {
      setError(typeof err === "string" ? err : "failed to save settings");
    } finally {
      setSaving(false);
    }
  }

  async function handleClearSettings() {
    try {
      await invoke("clear_settings");
      setConfig({
        has_steam_cookie: false,
        has_steamgriddb_key: false,
        avatar_url: null,
        persona_name: null,
      });
      setAvatarBroken(false);
      setCookieInput("");
      setGridKeyInput("");
      setReport(null);
      setSettingsOpen(false);
    } catch (err) {
      setError(typeof err === "string" ? err : "failed to clear settings");
    }
  }

  const filteredGames = useMemo<GameDrop[]>(() => {
    if (!report) return [];
    const term = query.trim().toLowerCase();
    const list = term
      ? report.games.filter(
          (game) =>
            game.name.toLowerCase().includes(term) ||
            String(game.app_id).includes(term)
        )
      : [...report.games];

    if (sortMode === "name") {
      list.sort((a, b) => a.name.localeCompare(b.name));
    } else if (sortMode === "playtime") {
      list.sort((a, b) => a.playtime_hours - b.playtime_hours);
    } else {
      list.sort(
        (a, b) =>
          b.cards_remaining - a.cards_remaining || a.name.localeCompare(b.name)
      );
    }
    return list;
  }, [report, query, sortMode]);

  const showAvatar = Boolean(config.avatar_url && !avatarBroken);

  return (
    <div className="app-shell">
      <div className="bg-glow" />

      <div className="app">
        <header className="header">
          <div className="header-left">
            <button
              className={`icon-btn icon-btn-round ${showAvatar ? "avatar-btn" : ""}`}
              onClick={() => setSettingsOpen(true)}
              title={
                config.persona_name
                  ? `${config.persona_name} (connected)`
                  : config.has_steam_cookie
                    ? "Steam connected"
                    : "Not connected"
              }
            >
              {showAvatar ? (
                <img
                  className="avatar-img"
                  src={config.avatar_url!}
                  alt=""
                  onError={() => setAvatarBroken(true)}
                />
              ) : (
                <User size={16} />
              )}
            </button>
            <span
              className={`status-dot ${
                config.has_steam_cookie ? "online" : ""
              }`}
              title={
                config.has_steam_cookie
                  ? "Session saved locally"
                  : "No Steam session"
              }
            />
          </div>

          <div className="header-center">
            <h1>SteamDrop Hub</h1>
          </div>

          <div className="header-right">
            <div className="pill-group">
              <button
                className="icon-btn"
                onClick={() => setSettingsOpen(true)}
                title="Settings"
              >
                <Settings size={16} />
              </button>
              <button
                className="icon-btn"
                onClick={refreshDrops}
                disabled={loading || !config.has_steam_cookie}
                title="Refresh drops"
              >
                <RefreshCw size={16} className={loading ? "spin" : ""} />
              </button>
            </div>
          </div>
        </header>

        <div className="main-content">
          <section className="hero">
            <div className="hero-label">
              <Layers size={14} />
              <span>Cards remaining</span>
            </div>
            <div className="hero-value">
              {report ? report.total_cards_remaining : 0}
              <span className="hero-unit">cards</span>
            </div>
          </section>

          {error && (
            <div className="notice">
              <AlertCircle size={16} />
              <span>{error}</span>
            </div>
          )}

          {report && report.games.length > 0 && (
            <div className="toolbar">
              <div className="toolbar-left">
                <div className="search-wrap">
                  <Search size={14} className="search-icon" />
                  <input
                    className="search"
                    type="text"
                    placeholder="Filter by game name or App ID..."
                    value={query}
                    onChange={(e) => setQuery(e.target.value)}
                  />
                </div>
                <select
                  className="select"
                  value={sortMode}
                  onChange={(e) => setSortMode(e.target.value as SortMode)}
                >
                  <option value="drops">Most drops</option>
                  <option value="name">Name (A-Z)</option>
                  <option value="playtime">Least playtime</option>
                </select>
              </div>
              <span className="subtitle">
                {filteredGames.length} of {report.games.length} games
              </span>
            </div>
          )}

          {!config.has_steam_cookie ? (
            <div className="empty">
              <div className="empty-icon">
                <Gamepad2 size={24} />
              </div>
              <h2>Connect your Steam account</h2>
              <p>
                Sign in directly via Steam (QR or Steam Guard supported), or
                paste your session cookie manually in Settings.
              </p>
              <div className="empty-actions">
                <button
                  className="btn btn-primary"
                  onClick={handleSteamLogin}
                  disabled={loginBusy}
                >
                  <LogIn size={15} />
                  <span>
                    {loginBusy ? "Waiting for login..." : "Sign in with Steam"}
                  </span>
                </button>
                <button className="btn" onClick={() => setSettingsOpen(true)}>
                  <KeyRound size={15} />
                  <span>Manual Cookie</span>
                </button>
              </div>
            </div>
          ) : loading && !report ? (
            <div className="empty">
              <div className="empty-icon">
                <RefreshCw size={22} className="spin" />
              </div>
              <h2>Scanning badges page...</h2>
              <p>Fetching games with remaining drops and resolving covers.</p>
            </div>
          ) : filteredGames.length > 0 ? (
            <main className="grid">
              {filteredGames.map((game) => (
                <article key={game.app_id} className="game-card">
                  <div className="cover-wrap">
                    <GameCover
                      appId={game.app_id}
                      name={game.name}
                      initialUrl={game.cover_url}
                    />
                  </div>
                  <div className="game-info">
                    <div className="game-title" title={game.name}>
                      {game.name}
                    </div>
                    <div className="game-drops">
                      <Layers size={14} className="game-drops-icon" />
                      <strong>{game.cards_remaining}</strong>
                      <span>
                        {game.cards_remaining === 1
                          ? "card remaining"
                          : "cards remaining"}
                      </span>
                    </div>
                  </div>
                </article>
              ))}
            </main>
          ) : (
            <div className="empty">
              <div className="empty-icon">
                <Gamepad2 size={24} />
              </div>
              <h2>No drops found</h2>
              <p>
                {report
                  ? "No games match your filter."
                  : "Click Refresh to check your Steam badges page."}
              </p>
            </div>
          )}
        </div>

        <footer className="footer">
          <span>Made by Volkihaar</span>
        </footer>

        {settingsOpen && (
          <div
            className="modal-backdrop"
            onClick={() => setSettingsOpen(false)}
          >
            <form
              className="modal"
              onClick={(e) => e.stopPropagation()}
              onSubmit={handleSaveSettings}
            >
              <h2>Settings</h2>

              <div className="field">
                <button
                  type="button"
                  className="btn btn-primary"
                  style={{ width: "100%", justifyContent: "center" }}
                  onClick={handleSteamLogin}
                >
                  <LogIn size={15} />
                  <span>Sign in with Steam window</span>
                </button>
                <p className="field-hint">
                  Opens Steam's official login page and grabs the session cookie
                  automatically. No password touches this app.
                </p>
              </div>

              <div className="field">
                <label htmlFor="steam-cookie">
                  Or paste cookie manually (steamLoginSecure)
                </label>
                <textarea
                  id="steam-cookie"
                  placeholder={
                    config.has_steam_cookie
                      ? "Saved locally. Paste a new value to replace it."
                      : "Paste steamLoginSecure value"
                  }
                  value={cookieInput}
                  onChange={(e) => setCookieInput(e.target.value)}
                />
                <p className="field-hint">
                  Stored locally in ~/.config/steamdrop-hub/config.json.
                </p>
              </div>

              <div className="field">
                <label htmlFor="sgdb-key">
                  SteamGridDB API key (optional)
                </label>
                <input
                  id="sgdb-key"
                  type="password"
                  placeholder={
                    config.has_steamgriddb_key
                      ? "Saved locally. Enter a new key to replace it."
                      : "Leave empty to use Steam CDN covers"
                  }
                  value={gridKeyInput}
                  onChange={(e) => setGridKeyInput(e.target.value)}
                />
              </div>

              <div className="modal-actions">
                <button
                  type="button"
                  className="btn btn-danger"
                  onClick={handleClearSettings}
                >
                  <Trash2 size={14} />
                  <span>Clear data</span>
                </button>
                <div className="modal-actions-right">
                  <button
                    type="button"
                    className="btn"
                    onClick={() => setSettingsOpen(false)}
                  >
                    Cancel
                  </button>
                  <button
                    type="submit"
                    className="btn btn-primary"
                    disabled={saving}
                  >
                    {saving ? "Saving..." : "Save"}
                  </button>
                </div>
              </div>
            </form>
          </div>
        )}
      </div>
    </div>
  );
}
