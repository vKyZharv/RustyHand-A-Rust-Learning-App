<script lang="ts">
  import { store } from "#lib/state/mission.svelte.ts";

  const totalMissions = $derived(store.missions.length);
  const completedCount = $derived(store.completedIds.length);
  const progressPct = $derived(
    totalMissions > 0 ? Math.round((completedCount / totalMissions) * 100) : 0
  );
  const lineCount = $derived(store.code ? store.code.split("\n").length : 0);
  const passedTests = $derived(
    store.result ? store.result.audits.filter((a) => a.passed).length : 0
  );
</script>

<footer
  class="flex h-7 shrink-0 select-none items-center justify-between border-t border-[var(--border)] bg-[var(--bg-panel)] px-4 font-mono text-[11px] text-[var(--text-muted)]"
>
  <div class="flex items-center gap-4">
    <span class="flex items-center gap-2">
      <span class="text-[var(--text-main)]">
        MISSIONS: {completedCount}/{totalMissions}
      </span>
      <span class="h-1.5 w-16 overflow-hidden rounded-full bg-[var(--bg-root)]">
        <span
          class="block h-full bg-[var(--accent-ok)] transition-all"
          style:width={`${progressPct}%`}
        ></span>
      </span>
      <span>{progressPct}%</span>
    </span>

    <span class="text-[var(--border)]">|</span>

    <span>
      {#if store.running}
        <span class="text-[var(--accent-gold)]">TESTING...</span>
      {:else if !store.result}
        STATUS: READY
      {:else if !store.result.compiled}
        <span class="text-[#f08c8e]">STATUS: BUILD ERROR</span>
      {:else if store.result.all_passed}
        <span class="text-[var(--accent-ok)]">
          TESTS: {passedTests}/{store.result.audits.length} OK
        </span>
      {:else}
        <span class="text-[#f08c8e]">
          TESTS: {passedTests}/{store.result.audits.length}
        </span>
      {/if}
    </span>
  </div>

  <div class="flex items-center gap-4">
    <span>
      LAST RUN:
      <span class="text-[var(--text-main)]">
        {store.result ? `${(store.result.elapsed_ms / 1000).toFixed(2)}s` : "--"}
      </span>
    </span>
    <span class="text-[var(--border)]">|</span>
    <span>LINES: <span class="text-[var(--text-main)]">{lineCount}</span></span>
    <span class="text-[var(--border)]">|</span>
    <span class="text-[var(--accent-gold)]">{store.totalPoints} XP</span>
  </div>
</footer>
