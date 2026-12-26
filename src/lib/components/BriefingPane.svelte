<script lang="ts">
  import { store } from "#lib/state/mission.svelte.ts";

  let missionsOpen = $state(true);
  let revealedHints = $state(0);

  $effect(() => {
    store.current?.id;
    revealedHints = 0;
  });

  const chapterGroups = $derived.by(() => {
    const map = new Map<
      number,
      { chapter: number; title: string; items: typeof store.missions }
    >();
    for (const m of store.missions) {
      let group = map.get(m.chapter);
      if (!group) {
        group = { chapter: m.chapter, title: m.chapter_title, items: [] };
        map.set(m.chapter, group);
      }
      group.items.push(m);
    }
    return [...map.values()].sort((a, b) => a.chapter - b.chapter);
  });

  function tokenize(text: string): { text: string; code: boolean }[] {
    return text.split("`").map((part, i) => ({ text: part, code: i % 2 === 1 }));
  }
</script>

<aside class="flex h-full min-h-0 flex-col gap-3">
  <!-- Top Card: Current Mission Brief -->
  <div
    class="flex min-h-0 flex-[6] flex-col overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)]"
  >
    {#if store.current}
      <div class="flex shrink-0 items-baseline gap-3 border-b border-[var(--border-soft)] bg-[var(--bg-card)]/60 px-4 py-3">
        <span class="font-mono text-xl font-bold text-[var(--text-muted)]/70">
          {String(store.current.chapter).padStart(2, "0")}
        </span>
        <div class="min-w-0 flex-1">
          <div class="flex items-center gap-2">
            <h1 class="truncate text-sm font-bold text-[var(--text-main)]">{store.current.title}</h1>
            {#if store.current.is_capstone}
              <span class="shrink-0 rounded bg-[var(--accent-gold)]/20 px-1.5 py-0.5 font-mono text-[9.5px] font-bold text-[var(--accent-gold)]">
                ★ PROJECT
              </span>
            {/if}
          </div>
          <p class="truncate text-[11px] text-[var(--text-muted)]">{store.current.subtitle}</p>
        </div>
      </div>

      <div class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-4 text-xs leading-relaxed">
        <section>
          <h2 class="mb-1.5 font-mono text-[10px] font-bold tracking-widest text-[var(--text-muted)] uppercase">
            Brief
          </h2>
          <p class="whitespace-pre-line text-[var(--text-main)]/90">{store.current.brief}</p>
        </section>

        {#if store.current.examples}
          <section>
            <h2 class="mb-1.5 font-mono text-[10px] font-bold tracking-widest text-[var(--text-muted)] uppercase">
              Expected Behaviour
            </h2>
            <pre
              class="overflow-x-auto rounded-md border border-[var(--border-soft)] bg-[var(--bg-editor)] p-3 font-mono text-[11px] leading-relaxed text-[var(--text-main)]/90"
            >{store.current.examples.trim()}</pre>
          </section>
        {/if}

        <section class="rounded-md border border-[var(--border)] bg-[var(--bg-card)] p-3">
          <h2 class="mb-2 text-xs font-semibold text-[var(--text-main)]">Requirements</h2>
          <ul class="flex flex-col gap-2">
            {#each store.current.requirements as req (req.test_name)}
              <li class="flex items-start gap-2">
                <span
                  class={[
                    "mt-0.5 flex h-4 w-4 shrink-0 items-center justify-center rounded-full text-[10px] font-bold",
                    store.auditPassed(req.test_name)
                      ? "bg-[var(--accent-ok)] text-[#0d1f14]"
                      : "border border-[var(--border)] text-[var(--text-muted)]",
                  ]}
                >
                  {store.auditPassed(req.test_name) ? "✓" : ""}
                </span>
                <span class="text-[var(--text-main)]/90">
                  {#each tokenize(req.label) as seg}
                    {#if seg.code}
                      <code class="rounded bg-[var(--bg-root)] px-1 py-0.5 font-mono text-[11px] text-[var(--accent-gold)]">
                        {seg.text}
                      </code>
                    {:else}
                      {seg.text}
                    {/if}
                  {/each}
                </span>
              </li>
            {/each}
          </ul>
        </section>

        {#if store.current.hints.length > 0}
          <section>
            <div class="mb-2 flex items-center justify-between">
              <h2 class="font-mono text-[10px] font-bold tracking-widest text-[var(--text-muted)] uppercase">
                Hints ({revealedHints}/{store.current.hints.length})
              </h2>
              {#if revealedHints < store.current.hints.length}
                <button
                  type="button"
                  onclick={() => (revealedHints += 1)}
                  class="cursor-pointer font-mono text-[10px] text-[var(--accent-gold)] hover:underline"
                >
                  Reveal next →
                </button>
              {:else}
                <button
                  type="button"
                  onclick={() => (revealedHints = 0)}
                  class="cursor-pointer font-mono text-[10px] text-[var(--text-muted)] hover:text-[var(--text-main)]"
                >
                  Hide all
                </button>
              {/if}
            </div>

            {#if revealedHints > 0}
              <ol class="flex flex-col gap-2">
                {#each store.current.hints.slice(0, revealedHints) as hint, i (i)}
                  <li
                    class="rounded border border-[var(--border-soft)] bg-[var(--bg-root)]/70 px-2.5 py-2 text-[11px] text-[var(--text-main)]/85"
                  >
                    <span class="mr-1.5 font-mono text-[var(--accent-gold)]">{i + 1}.</span>
                    {#each tokenize(hint) as seg}
                      {#if seg.code}
                        <code class="rounded bg-[var(--bg-card)] px-1 py-0.5 font-mono text-[10.5px] text-[var(--accent-gold)]">
                          {seg.text}
                        </code>
                      {:else}
                        {seg.text}
                      {/if}
                    {/each}
                  </li>
                {/each}
              </ol>
            {/if}
          </section>
        {/if}
      </div>
    {/if}
  </div>

  <!-- Bottom Card: Chapter-Grouped Missions Selector -->
  <div
    class={[
      "flex flex-col overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)]",
      missionsOpen ? "min-h-0 flex-[4]" : "shrink-0",
    ]}
  >
    <div class="flex shrink-0 items-center justify-between border-b border-[var(--border)] bg-[var(--bg-card)] px-3.5 py-2.5">
      <button
        type="button"
        onclick={() => (missionsOpen = !missionsOpen)}
        class="flex cursor-pointer items-center gap-2 text-left"
      >
        <span class="h-2 w-2 rounded-sm bg-[var(--accent-red)]"></span>
        <span class="font-mono text-xs font-bold tracking-widest text-[var(--text-main)] uppercase">
          Missions
        </span>
        <span class="font-mono text-[11px] text-[var(--accent-gold)]">
          {store.completedIds.length}/{store.missions.length}
        </span>
      </button>

      <div class="flex items-center gap-2">
        <button
          type="button"
          title="Toggle lock bypass while developing"
          onclick={() => (store.devUnlockAll = !store.devUnlockAll)}
          class={[
            "cursor-pointer rounded border px-1.5 py-0.5 font-mono text-[9.5px] transition",
            store.devUnlockAll
              ? "border-[var(--accent-gold)] text-[var(--accent-gold)]"
              : "border-[var(--border-soft)] text-[var(--text-muted)] hover:text-[var(--text-main)]",
          ]}
        >
          {store.devUnlockAll ? "🔓 Unlocked" : "🔒 Gated"}
        </button>
        <button
          type="button"
          onclick={() => (missionsOpen = !missionsOpen)}
          class="cursor-pointer font-mono text-xs text-[var(--text-muted)]"
        >
          {missionsOpen ? "▾" : "▸"}
        </button>
      </div>
    </div>

    {#if missionsOpen}
      <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-2.5">
        {#each chapterGroups as group (group.chapter)}
          <div>
            <div class="mb-1.5 flex items-center justify-between px-1 font-mono text-[10px] tracking-wider uppercase">
              <span class="font-bold text-[var(--text-muted)]">
                Ch. {String(group.chapter).padStart(2, "0")} · {group.title}
              </span>
              {#if !store.isChapterUnlocked(group.chapter)}
                <span class="text-[#f08c8e]">🔒 Locked</span>
              {:else if group.items.every((m) => store.isCompleted(m.id))}
                <span class="text-[var(--accent-ok)]">✓ Cleared</span>
              {/if}
            </div>

            <ul class="flex flex-col gap-1.5">
              {#each group.items as m (m.id)}
                <li>
                  <button
                    type="button"
                    disabled={!store.isMissionUnlocked(m)}
                    onclick={() => store.select(m.id)}
                    class={[
                      "flex w-full items-center justify-between gap-2 rounded-md border px-2.5 py-2 text-left transition",
                      !store.isMissionUnlocked(m)
                        ? "cursor-not-allowed border-[var(--border-soft)]/50 bg-[var(--bg-root)]/30 opacity-45"
                        : store.current?.id === m.id
                          ? "cursor-pointer border-[var(--accent-red)]/70 border-l-4 border-l-[var(--accent-red)] bg-[var(--bg-card)] text-[var(--text-main)]"
                          : "cursor-pointer border-[var(--border-soft)] bg-[var(--bg-root)]/55 text-[var(--text-muted)] hover:border-[var(--border)] hover:bg-[var(--bg-card)]/70 hover:text-[var(--text-main)]",
                    ]}
                  >
                    <div class="flex min-w-0 items-center gap-2">
                      <span
                        class={[
                          "flex h-5 w-5 shrink-0 items-center justify-center rounded font-mono text-[10px] font-bold",
                          !store.isMissionUnlocked(m)
                            ? "bg-[var(--bg-panel)] text-[var(--text-muted)]"
                            : store.isCompleted(m.id)
                              ? "bg-[var(--accent-ok)] text-[#0d1f14]"
                              : m.is_capstone
                                ? "bg-[var(--accent-gold)]/20 text-[var(--accent-gold)]"
                                : "border border-[var(--border)] bg-[var(--bg-panel)] text-[var(--text-muted)]",
                        ]}
                      >
                        {#if !store.isMissionUnlocked(m)}
                          🔒
                        {:else if store.isCompleted(m.id)}
                          ✓
                        {:else if m.is_capstone}
                          ★
                        {:else}
                          {m.order || m.chapter}
                        {/if}
                      </span>
                      <div class="min-w-0">
                        <div class="truncate text-xs font-semibold text-[var(--text-main)]">
                          {m.title}
                        </div>
                        {#if m.is_capstone}
                          <div class="font-mono text-[9.5px] text-[var(--accent-gold)]">
                            PROJECT · Unlocks Ch. {String(m.chapter + 1).padStart(2, "0")}
                          </div>
                        {/if}
                      </div>
                    </div>
                    <span class="shrink-0 rounded bg-[var(--bg-panel)] px-1.5 py-0.5 font-mono text-[10px] font-semibold text-[var(--accent-gold)]">
                      +{m.points}
                    </span>
                  </button>
                </li>
              {/each}
            </ul>
          </div>
        {/each}
      </div>
    {/if}
  </div>
</aside>
