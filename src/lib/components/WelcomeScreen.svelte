<script lang="ts">
  import { store } from "#lib/state/mission.svelte.ts";

  let name = $state("");
  let error = $state("");

  const chapterCount = $derived(store.chapterNumbers.length);
  const missionCount = $derived(store.missions.length);

  function prettyTheme(id: string): string {
    return id
      .split("_")
      .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
      .join(" ");
  }

  function handleStart(e: SubmitEvent) {
    e.preventDefault();
    const clean = name.trim();
    if (!clean) {
      error = "Enter a profile name to track your XP and drafts.";
      return;
    }
    error = "";
    store.createProfile(clean);
  }
</script>

<main class="flex min-h-0 flex-1 items-center justify-center overflow-y-auto p-6 text-[var(--text-main)]">
  <div
    class="w-full max-w-xl rounded-2xl border border-[var(--border)]"
    style="background-color: var(--bg-panel);"
  >
    <!-- Header -->
    <div
      class="flex items-center justify-between rounded-t-2xl border-b border-[var(--border)] px-6 py-4"
      style="background-color: var(--bg-card);"
    >
      <div class="flex items-center gap-3">
        <img src="inapp_favicon.png" alt="RustyHand" class="h-12 w-12 object-contain" />
        <div>
          <h1 class="font-mono text-sm font-bold tracking-[0.2em] text-[var(--accent-red)] uppercase">
            RustyHand
          </h1>
          <p class="text-[11px] text-[var(--text-muted)]">
            Interactive Rust Workbench
          </p>
        </div>
      </div>

      <div
        class="flex h-12 w-12 shrink-0 items-center justify-center rounded-lg border border-[var(--border)] p-1"
        style="background-color: var(--bg-root);"
      >
        <img
          src="/mascot/idle.gif"
          alt="Companion"
          class="h-full w-full object-contain [image-rendering:pixelated]"
        />
      </div>
    </div>

    <!-- Body -->
    <div class="flex flex-col gap-5 p-6">
      <div>
        <h2 class="text-xl font-bold tracking-tight text-[var(--text-main)]">
          Learn Rust by writing real, compiler-tested code.
        </h2>
        <p class="mt-1.5 text-xs leading-relaxed text-[var(--text-muted)]">
          Built for developers coming from Python, JavaScript, or starting fresh. Every mission compiles locally with
          <code class="rounded bg-[var(--bg-card)] px-1 py-0.5 font-mono text-[11px] text-[var(--accent-gold)]">cargo test</code>
          — completely offline.
        </p>
      </div>

      <!-- Feature Cards -->
      <div class="grid grid-cols-3 gap-2.5 font-mono text-[11px]">
        <div
          class="rounded-lg border border-[var(--border-soft)] p-3"
          style="background-color: var(--bg-card);"
        >
          <div class="text-base font-bold text-[var(--accent-gold)]">
            {chapterCount || 10} Chapters
          </div>
          <div class="mt-0.5 text-[10px] text-[var(--text-muted)]">
            {missionCount || 40} hands-on missions
          </div>
        </div>
        <div
          class="rounded-lg border border-[var(--border-soft)] p-3"
          style="background-color: var(--bg-card);"
        >
          <div class="text-base font-bold text-[var(--accent-ok)]">
            Real Rust
          </div>
          <div class="mt-0.5 text-[10px] text-[var(--text-muted)]">
            Live rustc feedback & tips
          </div>
        </div>
        <div
          class="rounded-lg border border-[var(--border-soft)] p-3"
          style="background-color: var(--bg-card);"
        >
          <div class="text-base font-bold text-[var(--accent-red)]">
            100% Local
          </div>
          <div class="mt-0.5 text-[10px] text-[var(--text-muted)]">
            Separate drafts & XP per user
          </div>
        </div>
      </div>

      <!-- Profile Form -->
      <form onsubmit={handleStart} class="flex flex-col gap-3">
        <label class="flex flex-col gap-1.5">
          <span class="font-mono text-[10.5px] font-bold tracking-widest text-[var(--accent-gold)] uppercase">
            Create Your Profile
          </span>
          <input
            type="text"
            bind:value={name}
            maxlength="24"
            placeholder="Enter a profile name..."
            class="w-full rounded-lg border border-[var(--border)] px-3.5 py-2.5 font-mono text-sm text-[var(--text-main)] outline-none transition placeholder:text-[var(--text-muted)]/60 focus:border-[var(--accent-gold)]"
            style="background-color: var(--bg-card);"
          />
        </label>

        {#if error}
          <p class="font-mono text-[11px] text-[var(--accent-red)]">{error}</p>
        {/if}

        <!-- Live Theme Picker -->
        {#if store.themes.length > 0}
          <div class="flex flex-col gap-1.5">
            <span class="font-mono text-[10px] tracking-widest text-[var(--text-muted)] uppercase">
              Pick a Theme
            </span>
            <div class="flex flex-wrap gap-1.5">
              {#each store.themes as theme (theme)}
                <button
                  type="button"
                  onclick={() => store.selectTheme(theme)}
                  class={[
                    "cursor-pointer rounded-md border px-2.5 py-1 font-mono text-[11px] transition",
                    store.activeTheme === theme
                      ? "border-[var(--accent-gold)] bg-[var(--bg-card)] font-semibold text-[var(--accent-gold)]"
                      : "border-[var(--border-soft)] bg-[var(--bg-root)] text-[var(--text-muted)] hover:text-[var(--text-main)]",
                  ]}
                >
                  {prettyTheme(theme)}
                </button>
              {/each}
            </div>
          </div>
        {/if}

        <button
          type="submit"
          class="mt-2 w-full cursor-pointer rounded-lg bg-[var(--accent-red)] px-4 py-2.5 font-sans text-sm font-semibold text-white transition hover:brightness-110"
        >
          Start Coding →
        </button>
      </form>
    </div>
  </div>
</main>
