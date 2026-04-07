export interface SessionStats {
  total_trash: number;
  total_silver: number;
  rare_drops: RareDropEntry[];
  trash_items: Record<string, number>;
  start_time: string | null;
  elapsed_seconds: number;
}

export interface RareDropEntry {
  item_name: string;
  quantity: number;
  timestamp: string;
}

export interface CaptureRegion {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface GrindSpot {
  id: string;
  name: string;
  region: string;
  trash_items: KnownItem[];
  rare_items: KnownItem[];
  silver_per_trash: number;
}

export interface KnownItem {
  name: string;
  aliases: string[];
}