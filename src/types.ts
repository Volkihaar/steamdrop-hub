export interface PublicConfig {
  has_steam_cookie: boolean;
  has_steamgriddb_key: boolean;
  avatar_url?: string | null;
  persona_name?: string | null;
}

export interface GameDrop {
  app_id: number;
  name: string;
  cards_remaining: number;
  playtime_hours: number;
  est_hours_left: number;
  cover_url: string;
}

export interface DropsReport {
  games: GameDrop[];
  total_games: number;
  total_cards_remaining: number;
  total_est_hours: number;
  avatar_url?: string | null;
  persona_name?: string | null;
}

export type SortMode = "drops" | "name" | "playtime";
