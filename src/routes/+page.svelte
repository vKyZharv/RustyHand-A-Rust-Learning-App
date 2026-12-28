<script lang="ts">
  import { onMount } from "svelte";
  import { store } from "#lib/state/mission.svelte.ts";
  import WelcomeScreen from "#lib/components/WelcomeScreen.svelte";
  import TopBar from "#lib/components/TopBar.svelte";
  import BriefingPane from "#lib/components/BriefingPane.svelte";
  import CodePane from "#lib/components/CodePane.svelte";
  import DocsPane from "#lib/components/DocsPane.svelte";
  import StatusFooter from "#lib/components/StatusFooter.svelte";

  let emptyZipInput = $state<HTMLInputElement>();
  let emptyError = $state("");

  onMount(() => {
    void store.init();
  });

  async function handleEmptyImport(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    emptyError = "";
    try {
      await store.importChapterZip(file);
    } catch (err) {
      emptyError = String(err);
    }
  }
</script>

<div class="relative isolate flex h-screen w-screen flex-col overflow-hidden bg-[var(--bg-root)] text-[var(--text-main)]">
  <div class="bg-emblem-layer" aria-hidden="true"></div>

  <div class="workbench-shell relative z-10 flex min-h-0 flex-1 flex-col">
    {#if !store.initialized}
      <main class="flex flex-1 flex-col items-center justify-center gap-3 font-mono text-xs text-[var(--text-muted)]">
        <img src="/favicon.png" alt="RustyHand" class="h-12 w-12" />
        <span>Loading RustyHand...</span>
      </main>
    {:else if store.needsOnboarding}
      {#if store.cargoError}
        <div class="flex shrink-0 items-center justify-between border-b border-[var(--accent-red)]/50 bg-[var(--accent-red)]/15 px-4 py-1.5 font-mono text-[11px] text-[#f4a4a6]">
          <span>⚠ {store.cargoError}</span>
          <button
            type="button"
            onclick={() => store.checkCargo()}
            class="cursor-pointer rounded border border-[var(--accent-red)]/50 px-2 py-0.5 text-[10px] hover:bg-[var(--accent-red)]/20"
          >
            Retry
          </button>
        </div>
      {/if}
      <WelcomeScreen />
    {:else}
      <TopBar />

      {#if store.cargoError}
        <div class="flex shrink-0 items-center justify-between border-b border-[var(--accent-red)]/50 bg-[var(--accent-red)]/15 px-4 py-1.5 font-mono text-[11px] text-[#f4a4a6]">
          <span>⚠ {store.cargoError}</span>
          <button
            type="button"
            onclick={() => store.checkCargo()}
            class="cursor-pointer rounded border border-[var(--accent-red)]/50 px-2 py-0.5 text-[10px] hover:bg-[var(--accent-red)]/20"
          >
            Retry
          </button>
        </div>
      {/if}

      {#if store.missions.length === 0}
        <main class="flex flex-1 items-center justify-center p-6">
          <div class="flex w-full max-w-md flex-col items-center gap-4 rounded-xl border border-[var(--border)] bg-[var(--bg-panel)] p-6 text-center">
            <img src="/favicon.png" alt="RustyHand" class="h-12 w-12" />
            <span class="font-mono text-xs font-bold tracking-widest text-[var(--accent-gold)] uppercase">
              No Chapters Installed
            </span>
            <p class="text-xs leading-relaxed text-[var(--text-muted)]">
              Import a chapter <code class="rounded bg-[var(--bg-card)] px-1 py-0.5 font-mono text-[var(--text-main)]">.zip</code> or drop
              <code class="rounded bg-[var(--bg-card)] px-1 py-0.5 font-mono text-[var(--text-main)]">.mis</code> files into
              <code class="rounded bg-[var(--bg-card)] px-1 py-0.5 font-mono text-[var(--accent-gold)]">~/.config/rustyhand/missions/</code>.
            </p>

            {#if emptyError || store.result?.stderr}
              <pre class="max-h-36 w-full overflow-auto rounded border border-[var(--accent-red)]/40 bg-[var(--bg-editor)] p-2.5 text-left font-mono text-[10.5px] text-[#f08c8e]">{emptyError || store.result?.stderr}</pre>
            {/if}

            <input
              bind:this={emptyZipInput}
              type="file"
              accept=".zip"
              onchange={handleEmptyImport}
              class="hidden"
            />

            <div class="flex items-center gap-2">
              <button
                type="button"
                onclick={() => emptyZipInput?.click()}
                class="cursor-pointer rounded-md bg-[var(--accent-red)] px-4 py-2 text-xs font-semibold text-white transition hover:brightness-110"
              >
                + Import Chapter (.zip)
              </button>
              <button
                type="button"
                onclick={() => store.reloadAll()}
                class="cursor-pointer rounded-md border border-[var(--border)] bg-[var(--bg-card)] px-3 py-2 text-xs text-[var(--text-main)] transition hover:border-[var(--accent-gold)]"
              >
                Reload
              </button>
            </div>
          </div>
        </main>
      {:else}
        <main class="grid min-h-0 flex-1 grid-cols-[minmax(280px,26%)_1fr_minmax(280px,27%)] gap-3 p-3">
          <BriefingPane />
          <CodePane />
          <DocsPane />
        </main>
      {/if}

      <StatusFooter />
    {/if}
  </div>
</div>
