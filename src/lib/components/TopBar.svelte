<script lang="ts">
  import { store } from "#lib/state/mission.svelte.ts";

  let missionMenuOpen = $state(false);
  let themeMenuOpen = $state(false);
  let profileMenuOpen = $state(false);
  let newProfileName = $state("");
  let zipInput: HTMLInputElement;
  let importStatus = $state("");

  function formatThemeName(name: string): string {
    return name
      .replace(/[-_]+/g, " ")
      .replace(/\b\w/g, (c) => c.toUpperCase());
  }

  function flashStatus(msg: string) {
    importStatus = msg;
    setTimeout(() => {
      if (importStatus === msg) importStatus = "";
    }, 3000);
  }

  async function handleZipSelected(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    try {
      const count = await store.importChapterZip(file);
      flashStatus(`Imported ${count} mission(s)`);
    } catch (err) {
      flashStatus(`Import failed: ${String(err)}`);
    }
  }

  async function handleReload() {
    await store.reloadAll();
    flashStatus("Reloaded missions & themes");
  }

  async function pickMission(id: string) {
    missionMenuOpen = false;
    await store.select(id);
  }

  async function pickTheme(name: string) {
    themeMenuOpen = false;
    await store.selectTheme(name);
  }

  function pickProfile(id: string) {
    profileMenuOpen = false;
    store.switchProfile(id);
  }

  function handleCreateProfile(e: SubmitEvent) {
    e.preventDefault();
    if (!newProfileName.trim()) return;
    store.createProfile(newProfileName);
    newProfileName = "";
    profileMenuOpen = false;
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      missionMenuOpen = false;
      themeMenuOpen = false;
      profileMenuOpen = false;
    }
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<header
  class="relative z-20 flex h-12 shrink-0 select-none items-center justify-between border-b border-[var(--border)] bg-[var(--bg-panel)] px-4 text-xs"
>
  <div class="flex min-w-0 items-center gap-3">
    <img
      src="/inapp_favicon.png"
      alt="RustyHand"
      class="h-12 w-12 object-contain"
    />
    <span class="shrink-0 font-mono text-sm font-black tracking-wider">
      <span class="text-[var(--accent-red)]">RUSTY</span><span class="text-[var(--accent-gold)]">HAND</span>
    </span>
    <span class="text-[var(--border)]">/</span>

    <div class="relative min-w-0">
      <button
        type="button"
        onclick={() => {
          missionMenuOpen = !missionMenuOpen;
          themeMenuOpen = false;
          profileMenuOpen = false;
        }}
        class="flex cursor-pointer items-center gap-2 rounded border border-transparent px-2 py-1 font-medium text-[var(--text-main)] transition hover:border-[var(--border)] hover:bg-[var(--bg-card)]"
      >
        {#if store.current}
          <span class="font-mono text-[11px] text-[var(--accent-gold)]">
            {String(store.current.chapter).padStart(2, "0")}
          </span>
          <span class="truncate">{store.current.title}</span>
        {:else}
          <span>Select Mission</span>
        {/if}
        <span class="text-[10px] text-[var(--text-muted)]">{missionMenuOpen ? "▴" : "▾"}</span>
      </button>

      {#if missionMenuOpen}
        <div
          class="absolute left-0 top-10 w-80 overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)] shadow-2xl"
        >
          <div
            class="flex items-center justify-between border-b border-[var(--border-soft)] bg-[var(--bg-card)] px-3 py-2 font-mono text-[10px] tracking-widest text-[var(--text-muted)] uppercase"
          >
            <span>Missions</span>
            <span>{store.completedIds.length}/{store.missions.length} Done</span>
          </div>
          <ul class="max-h-72 overflow-y-auto py-1">
            {#each store.missions as m (m.id)}
              <li>
                <button
                  type="button"
                  disabled={!store.isMissionUnlocked(m)}
                  onclick={() => pickMission(m.id)}
                  class={[
                    "flex w-full items-center justify-between px-3 py-2 text-left transition",
                    !store.isMissionUnlocked(m)
                      ? "cursor-not-allowed text-[var(--text-muted)] opacity-45"
                      : store.current?.id === m.id
                        ? "cursor-pointer bg-[var(--bg-card)] text-[var(--text-main)]"
                        : "cursor-pointer text-[var(--text-muted)] hover:bg-[var(--bg-card)]/60 hover:text-[var(--text-main)]",
                  ]}
                >
                  <div class="flex min-w-0 items-center gap-2.5">
                    <span
                      class={[
                        "flex h-5 w-5 shrink-0 items-center justify-center rounded font-mono text-[10px] font-bold",
                        !store.isMissionUnlocked(m)
                          ? "bg-[var(--bg-card)] text-[var(--text-muted)]"
                          : store.isCompleted(m.id)
                            ? "bg-[var(--accent-ok)] text-[#0d1f14]"
                            : m.is_capstone
                              ? "bg-[var(--accent-gold)]/20 text-[var(--accent-gold)]"
                              : "border border-[var(--border)] text-[var(--text-muted)]",
                      ]}
                    >
                      {#if !store.isMissionUnlocked(m)}
                        🔒
                      {:else if store.isCompleted(m.id)}
                        ✓
                      {:else if m.is_capstone}
                        ★
                      {:else}
                        {String(m.chapter).padStart(2, "0")}
                      {/if}
                    </span>
                    <div class="min-w-0">
                      <div class="truncate text-xs font-medium text-[var(--text-main)]">
                        {m.title}
                      </div>
                      <div class="truncate text-[10px] text-[var(--text-muted)]">
                        Ch. {m.chapter_roman} · {m.chapter_title}
                      </div>
                    </div>
                  </div>
                  <span class="shrink-0 font-mono text-[10px] text-[var(--accent-gold)]">+{m.points} XP</span>
                </button>
              </li>
            {/each}
          </ul>
        </div>
      {/if}
    </div>
  </div>

  <div class="flex shrink-0 items-center gap-2">
    {#if importStatus}
      <span class="rounded bg-[var(--bg-card)] px-2 py-1 font-mono text-[10.5px] text-[var(--accent-gold)]">
        {importStatus}
      </span>
    {/if}

    <input
      bind:this={zipInput}
      type="file"
      accept=".zip"
      onchange={handleZipSelected}
      class="hidden"
    />

    <button
      type="button"
      onclick={() => zipInput?.click()}
      class="cursor-pointer rounded-md border border-[var(--border)] bg-[var(--bg-card)] px-2.5 py-1 text-[11px] font-medium text-[var(--text-main)] transition hover:border-[var(--accent-gold)]"
    >
      + Import Chapter
    </button>

    <div class="relative shrink-0">
      <button
        type="button"
        onclick={() => {
          themeMenuOpen = !themeMenuOpen;
          missionMenuOpen = false;
          profileMenuOpen = false;
        }}
        class="flex cursor-pointer items-center gap-1.5 rounded-md border border-[var(--border)] bg-[var(--bg-card)] px-2.5 py-1 text-[11px] text-[var(--text-main)] transition hover:border-[var(--accent-gold)]"
      >
        <span class="h-2 w-2 rounded-full bg-[var(--accent-red)]"></span>
        <span>{formatThemeName(store.activeTheme)}</span>
        <span class="text-[10px] text-[var(--text-muted)]">{themeMenuOpen ? "▴" : "▾"}</span>
      </button>

      {#if themeMenuOpen}
        <div
          class="absolute right-0 top-10 w-48 overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)] shadow-2xl"
        >
          <div
            class="border-b border-[var(--border-soft)] bg-[var(--bg-card)] px-3 py-2 font-mono text-[10px] tracking-widest text-[var(--text-muted)] uppercase"
          >
            Themes
          </div>
          <ul class="max-h-52 overflow-y-auto py-1">
            {#each store.themes as t (t)}
              <li>
                <button
                  type="button"
                  onclick={() => pickTheme(t)}
                  class={[
                    "flex w-full cursor-pointer items-center justify-between px-3 py-1.5 text-left text-xs transition",
                    t === store.activeTheme
                      ? "bg-[var(--bg-card)] font-semibold text-[var(--accent-gold)]"
                      : "text-[var(--text-muted)] hover:bg-[var(--bg-card)]/60 hover:text-[var(--text-main)]",
                  ]}
                >
                  <span class="truncate">{formatThemeName(t)}</span>
                  {#if t === store.activeTheme}
                    <span class="font-mono text-[10px]">✓</span>
                  {/if}
                </button>
              </li>
            {/each}
          </ul>
        </div>
      {/if}
    </div>

    <button
        type="button"
        title="Open ~/.config/rustyhand folder"
        onclick={() => store.openConfigDir().catch((e) => flashStatus(String(e)))}
        class="cursor-pointer rounded-md border border-[var(--border)] bg-[var(--bg-card)] px-2 py-1 text-[11px] text-[var(--text-muted)] transition hover:border-[var(--accent-gold)] hover:text-[var(--text-main)]"
    >
        Config
    </button>

    <button
      type="button"
      title="Reload ~/.config/rustyhand missions & themes"
      onclick={handleReload}
      class="cursor-pointer rounded-md border border-[var(--border)] bg-[var(--bg-card)] px-2 py-1 font-mono text-[11px] text-[var(--text-muted)] transition hover:border-[var(--accent-gold)] hover:text-[var(--text-main)]"
    >
      ↻
    </button>

    <div class="relative shrink-0">
      <button
        type="button"
        onclick={() => {
          profileMenuOpen = !profileMenuOpen;
          missionMenuOpen = false;
          themeMenuOpen = false;
        }}
        class="flex cursor-pointer items-center gap-2 rounded-md border border-[var(--accent-gold)]/40 bg-[var(--bg-card)] px-3 py-1 text-[11px] transition hover:border-[var(--accent-gold)]"
      >
        <span class="h-2 w-2 rounded-full bg-[var(--accent-gold)]"></span>
        <span class="font-medium text-[var(--text-main)]">
          {store.activeProfile?.name ?? "Profile"}
        </span>
        <span class="text-[var(--text-muted)]">·</span>
        <span class="font-mono font-semibold text-[var(--accent-gold)]">{store.totalPoints} XP</span>
        <span class="text-[10px] text-[var(--text-muted)]">{profileMenuOpen ? "▴" : "▾"}</span>
      </button>

      {#if profileMenuOpen}
        <div
          class="absolute right-0 top-10 w-64 overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)] shadow-2xl"
        >
          <div
            class="border-b border-[var(--border-soft)] bg-[var(--bg-card)] px-3 py-2 font-mono text-[10px] tracking-widest text-[var(--text-muted)] uppercase"
          >
            Profiles
          </div>

          <ul class="max-h-52 overflow-y-auto py-1">
            {#each store.profiles as p (p.id)}
              <li class="flex items-center justify-between px-2 py-0.5">
                <button
                  type="button"
                  onclick={() => pickProfile(p.id)}
                  class={[
                    "flex flex-1 cursor-pointer items-center justify-between rounded px-2 py-1.5 text-left text-xs transition",
                    p.id === store.activeProfileId
                      ? "bg-[var(--bg-card)] font-semibold text-[var(--text-main)]"
                      : "text-[var(--text-muted)] hover:bg-[var(--bg-card)]/60 hover:text-[var(--text-main)]",
                  ]}
                >
                  <span class="truncate">{p.name}</span>
                  <span class="font-mono text-[10px] text-[var(--text-muted)]">
                    {p.completedIds.length}/{store.missions.length}
                  </span>
                </button>

                {#if store.profiles.length > 1}
                  <button
                    type="button"
                    title="Delete profile"
                    onclick={() => store.deleteProfile(p.id)}
                    class="ml-1 cursor-pointer rounded px-1.5 py-1 text-[10px] text-[var(--text-muted)] hover:bg-[var(--accent-red)]/20 hover:text-[#f08c8e]"
                  >
                    ✕
                  </button>
                {/if}
              </li>
            {/each}
          </ul>

          <form
            onsubmit={handleCreateProfile}
            class="flex items-center gap-1.5 border-t border-[var(--border-soft)] bg-[var(--bg-card)] p-2"
          >
            <input
              type="text"
              bind:value={newProfileName}
              placeholder="New profile..."
              maxlength="24"
              class="min-w-0 flex-1 rounded border border-[var(--border)] bg-[var(--bg-editor)] px-2 py-1 text-[11px] text-[var(--text-main)] outline-none focus:border-[var(--accent-gold)]"
            />
            <button
              type="submit"
              class="cursor-pointer rounded bg-[var(--accent-gold)] px-2.5 py-1 text-[11px] font-semibold text-[#170e10] hover:brightness-110"
            >
              Add
            </button>
          </form>
        </div>
      {/if}
    </div>
  </div>
</header>
