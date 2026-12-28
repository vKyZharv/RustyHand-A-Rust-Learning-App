import { invoke } from "@tauri-apps/api/core";
import type { MissionSummary, MissionView, RunResult } from "#lib/types/mission.ts";

const PROFILES_KEY = "rustyhand_profiles_v1";
const ACTIVE_PROFILE_KEY = "rustyhand_active_profile_v1";
const THEME_KEY = "rustyhand_theme_v1";
const LEGACY_PROGRESS_KEY = "rustyhand_completed_v1";
const LEGACY_DRAFTS_KEY = "rustyhand_drafts_v1";
const cargoError = $state("");

export interface MemoryEntry {
  id: string;
  label: string;
  missionId: string;
  code: string;
  savedAt: string;
}

export interface Profile {
  id: string;
  name: string;
  completedIds: string[];
  drafts: Record<string, string>;
  memory?: MemoryEntry[];
  clipboard?: string[];
}

function loadJson<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    return raw ? (JSON.parse(raw) as T) : fallback;
  } catch {
    return fallback;
  }
}

function shortHash(text: string): string {
  const normalized = text.replace(/\r\n/g, "\n");
  let h = 0x811c9dc5;
  for (let i = 0; i < normalized.length; i++) {
    h ^= normalized.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  return (h >>> 0).toString(36);
}

function draftKey(missionId: string, starterCode: string): string {
  return `${missionId}::${shortHash(starterCode)}`;
}

function pruneMissionDrafts(
  drafts: Record<string, string>,
  missionId: string
): Record<string, string> {
  const prefix = `${missionId}::`;
  const next: Record<string, string> = {};
  for (const [k, v] of Object.entries(drafts)) {
    if (k !== missionId && !k.startsWith(prefix)) {
      next[k] = v;
    }
  }
  return next;
}

class MissionStore {
  initialized = $state(false);
  missions = $state<MissionSummary[]>([]);
  current = $state<MissionView | null>(null);
  code = $state("");
  running = $state(false);
  result = $state<RunResult | null>(null);
  devUnlockAll = $state(false);

  themes = $state<string[]>([]);
  activeTheme = $state("midnight_sapphire");

  profiles = $state<Profile[]>([]);
  activeProfileId = $state("");

  needsOnboarding = $derived(this.initialized && this.profiles.length === 0);

  activeProfile = $derived(
    this.profiles.find((p) => p.id === this.activeProfileId) ?? this.profiles[0] ?? null
  );

  completedIds = $derived(this.activeProfile?.completedIds ?? []);
  drafts = $derived(this.activeProfile?.drafts ?? {});
  memory = $derived(this.activeProfile?.memory ?? []);
  clipboard = $derived(this.activeProfile?.clipboard ?? []);

  chapterNumbers = $derived(
    [...new Set(this.missions.map((m) => m.chapter))].sort((a, b) => a - b)
  );

  totalPoints = $derived(
    this.missions
      .filter((m) => this.completedIds.includes(m.id))
      .reduce((sum, m) => sum + m.points, 0)
  );

  nextMission = $derived.by(() => {
    if (!this.current) return null;
    const idx = this.missions.findIndex((m) => m.id === this.current?.id);
    if (idx < 0 || idx + 1 >= this.missions.length) return null;
    return this.missions[idx + 1];
  });

  hasNext = $derived(
    this.nextMission !== null && this.isMissionUnlocked(this.nextMission)
  );

  isChapterUnlocked(chapter: number): boolean {
    if (this.devUnlockAll) return true;
    const idx = this.chapterNumbers.indexOf(chapter);
    if (idx <= 0) return true;

    const prevChapter = this.chapterNumbers[idx - 1];
    const prevMissions = this.missions.filter((m) => m.chapter === prevChapter);
    const capstones = prevMissions.filter((m) => m.is_capstone);

    return capstones.length > 0
      ? capstones.every((m) => this.isCompleted(m.id))
      : prevMissions.every((m) => this.isCompleted(m.id));
  }

  isMissionUnlocked(m: MissionSummary): boolean {
    return this.isChapterUnlocked(m.chapter);
  }

  private persistProfiles() {
    try {
      localStorage.setItem(PROFILES_KEY, JSON.stringify(this.profiles));
      localStorage.setItem(ACTIVE_PROFILE_KEY, this.activeProfileId);
    } catch {
      /* ignore quota errors */
    }
  }

  private updateActiveProfile(updater: (p: Profile) => Profile) {
    if (!this.activeProfileId) return;
    this.profiles = this.profiles.map((p) =>
      p.id === this.activeProfileId ? updater(p) : p
    );
    this.persistProfiles();
  }

  private getDraftFor(profile: Profile | null | undefined, mission: MissionView): string {
    const key = draftKey(mission.id, mission.starter_code);
    return profile?.drafts[key] ?? mission.starter_code;
  }

  private saveDraft(mission: MissionView, value: string) {
    if (!this.activeProfileId) return;
    const key = draftKey(mission.id, mission.starter_code);
    this.updateActiveProfile((p) => {
      const cleaned = pruneMissionDrafts(p.drafts, mission.id);
      cleaned[key] = value;
      return { ...p, drafts: cleaned };
    });
  }

  private initProfiles() {
    const saved = loadJson<Profile[]>(PROFILES_KEY, []);
    if (saved.length > 0) {
      this.profiles = saved.map((p) => ({
        ...p,
        memory: p.memory ?? [],
        clipboard: p.clipboard ?? [],
      }));
      const savedActive = localStorage.getItem(ACTIVE_PROFILE_KEY) ?? "";
      this.activeProfileId = this.profiles.some((p) => p.id === savedActive)
        ? savedActive
        : this.profiles[0].id;
      return;
    }

    // Leave profiles empty so WelcomeScreen prompts the user to create one
    this.profiles = [];
    this.activeProfileId = "";
  }

  async applyTheme(requested?: string) {
    try {
      this.themes = await invoke<string[]>("list_themes");
      if (this.themes.length === 0) return;

      const saved = localStorage.getItem(THEME_KEY) ?? this.activeTheme;
      const desired = requested ?? saved;
      const target = this.themes.includes(desired) ? desired : this.themes[0];

      const css = await invoke<string>("load_theme", { name: target });
      let el = document.getElementById("rustyhand-external-theme");
      if (!el) {
        el = document.createElement("style");
        el.id = "rustyhand-external-theme";
        document.head.appendChild(el);
      }
      el.textContent = css;
      this.activeTheme = target;
      localStorage.setItem(THEME_KEY, target);
    } catch {
      /* fallback to built-in app.css variables */
    }
  }

  async selectTheme(name: string) {
    await this.applyTheme(name);
  }

  async reloadAll() {
    await this.applyTheme();
    try {
      const prevId = this.current?.id;
      this.missions = await invoke<MissionSummary[]>("list_missions");
      if (this.missions.length === 0) {
        this.current = null;
        this.code = "";
        this.result = null;
        return;
      }
      const keep = prevId
        ? this.missions.find((m) => m.id === prevId && this.isMissionUnlocked(m))
        : undefined;
      await this.select(keep ? keep.id : this.missions[0].id, false);
    } catch (err) {
      this.result = {
        compiled: false,
        all_passed: false,
        elapsed_ms: 0,
        audits: [],
        diagnostics: [],
        failure_details: "",
        stderr: `Failed to load missions: ${String(err)}`,
      };
    }
  }

  async importChapterZip(file: File): Promise<number> {
    const buffer = await file.arrayBuffer();
    const bytes = Array.from(new Uint8Array(buffer));
    const count = await invoke<number>("import_chapter_zip", {
      filename: file.name,
      bytes,
    });
    await this.reloadAll();
    return count;
  }

  async init() {
    try {
      this.initProfiles();
      await this.reloadAll();
    } finally {
      this.initialized = true;
    }
  }

  switchProfile(id: string) {
    if (id === this.activeProfileId || !this.profiles.some((p) => p.id === id)) return;
    if (this.current) this.saveDraft(this.current, this.code);
    this.activeProfileId = id;
    this.persistProfiles();
    if (this.current) {
      if (!this.isChapterUnlocked(this.current.chapter) && this.missions.length > 0) {
        void this.select(this.missions[0].id, false);
        return;
      }
      const target = this.profiles.find((p) => p.id === id);
      this.code = this.getDraftFor(target, this.current);
      this.result = null;
    }
  }

  createProfile(rawName: string) {
    const name = rawName.trim();
    if (!name) return;
    if (this.current && this.activeProfileId) {
      this.saveDraft(this.current, this.code);
    }

    const isFirst = this.profiles.length === 0;
    const legacyCompleted = isFirst ? loadJson<string[]>(LEGACY_PROGRESS_KEY, []) : [];
    const legacyDrafts = isFirst ? loadJson<Record<string, string>>(LEGACY_DRAFTS_KEY, {}) : {};
    if (isFirst) {
      try {
        localStorage.removeItem(LEGACY_PROGRESS_KEY);
        localStorage.removeItem(LEGACY_DRAFTS_KEY);
      } catch {
        /* ignore storage errors */
      }
    }

    const profile: Profile = {
      id: `p_${Date.now()}`,
      name,
      completedIds: legacyCompleted,
      drafts: legacyDrafts,
      memory: [],
      clipboard: [],
    };
    this.profiles = [...this.profiles, profile];
    this.activeProfileId = profile.id;
    this.persistProfiles();

    if (this.missions.length > 0) {
      void this.select(this.missions[0].id, false);
    }
  }

  deleteProfile(id: string) {
    this.profiles = this.profiles.filter((p) => p.id !== id);
    if (this.profiles.length === 0) {
      this.activeProfileId = "";
      this.result = null;
      this.persistProfiles();
      return;
    }
    if (this.activeProfileId === id) {
      this.activeProfileId = this.profiles[0].id;
      if (this.missions.length > 0) {
        void this.select(this.missions[0].id, false);
      }
    }
    this.persistProfiles();
  }

  async select(id: string, savePrevious = true) {
    const summary = this.missions.find((m) => m.id === id);
    if (summary && !this.isMissionUnlocked(summary)) return;
    if (savePrevious && this.current) this.saveDraft(this.current, this.code);
    const view = await invoke<MissionView>("load_mission", { id });
    this.current = view;
    this.code = this.getDraftFor(this.activeProfile, view);
    this.result = null;
  }

  updateCode(next: string) {
    this.code = next;
    if (this.current) this.saveDraft(this.current, next);
  }

  saveMemory(rawLabel?: string) {
    if (!this.current) return;
    const time = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
    const trimmed = rawLabel?.trim() ?? "";
    const label = trimmed.length > 0 ? trimmed : `Ch. ${this.current.chapter_roman} · ${time}`;
    const entry: MemoryEntry = {
      id: `mem_${Date.now()}`,
      label,
      missionId: this.current.id,
      code: this.code,
      savedAt: time,
    };
    this.updateActiveProfile((p) => ({
      ...p,
      memory: [entry, ...(p.memory ?? [])].slice(0, 15),
    }));
  }

  deleteMemory(id: string) {
    this.updateActiveProfile((p) => ({
      ...p,
      memory: (p.memory ?? []).filter((m) => m.id !== id),
    }));
  }

  pushClipboard(text: string) {
    if (!text) return;
    this.updateActiveProfile((p) => ({
      ...p,
      clipboard: [text, ...(p.clipboard ?? []).filter((c) => c !== text)].slice(0, 10),
    }));
  }

  clearClipboard() {
    this.updateActiveProfile((p) => ({ ...p, clipboard: [] }));
  }

  async run() {
    if (!this.current || this.running) return;
    this.running = true;
    try {
      const res = await invoke<RunResult>("run_mission", {
        id: this.current.id,
        code: this.code,
      });
      this.result = res;
      if (res.all_passed && !this.completedIds.includes(this.current.id)) {
        const missionId = this.current.id;
        this.updateActiveProfile((p) => ({
          ...p,
          completedIds: [...p.completedIds, missionId],
        }));
      }
    } catch (err) {
      this.result = {
        compiled: false,
        all_passed: false,
        elapsed_ms: 0,
        audits: [],
        diagnostics: [],
        failure_details: "",
        stderr: String(err),
      };
    } finally {
      this.running = false;
    }
  }

  async nextChapter() {
    if (this.nextMission && this.isMissionUnlocked(this.nextMission)) {
      await this.select(this.nextMission.id);
    }
  }

  
  async checkCargo() {
      try {
          await invoke("check_cargo");
          this.cargoError = "";
    } catch (err) {
          this.cargoError = String(err);
    }
  }


  reset() {
    if (!this.current) return;
    const missionId = this.current.id;
    this.code = this.current.starter_code;
    this.updateActiveProfile((p) => ({
      ...p,
      drafts: pruneMissionDrafts(p.drafts, missionId),
    }));
    this.result = null;
  }

  isCompleted(id: string): boolean {
    return this.completedIds.includes(id);
  }

  auditPassed(testName: string): boolean {
    return this.result?.audits.some((a) => a.name === testName && a.passed) ?? false;
  }
}

export const store = new MissionStore();
