<script lang="ts">
  import { store } from "#lib/state/mission.svelte.ts";

  type MascotState = "idle" | "thinking" | "happy" | "error";
  type DocBlock = { kind: "code" | "text"; content: string };

  let activeSection = $state<"why" | "how" | "hood">("why");
  let tipIndex = $state(0);
  let mascotMissing = $state(false);

  $effect(() => {
    store.current?.id;
    activeSection = "why";
    tipIndex = 0;
  });

  const mascotState = $derived.by<MascotState>(() => {
    if (store.running) return "thinking";
    if (!store.result) return "idle";
    return store.result.all_passed ? "happy" : "error";
  });

  const mascotSrc = $derived(`/mascot/${mascotState}.gif`);

  $effect(() => {
    mascotState;
    mascotMissing = false;
  });

  const tips = $derived.by(() => {
    const m = store.current;
    if (!m) return [];
    if (m.steward_tips && m.steward_tips.length > 0) return m.steward_tips;
    return m.steward_note ? [m.steward_note] : [];
  });

  const activeDocText = $derived.by(() => {
    const m = store.current;
    if (!m) return "";
    if (!m.docs_why && !m.docs_how && !m.docs_under_the_hood) {
      return m.lesson;
    }
    if (activeSection === "why") return m.docs_why || m.lesson;
    if (activeSection === "how") return m.docs_how || m.lesson;
    return m.docs_under_the_hood || m.docs_how || m.lesson;
  });

function parseBlocks(raw: string): DocBlock[] {
    const parts = raw.trim().split(/(?:```|~~~)(?:rust)?\n?/);
    return parts
      .map((content, i) => ({
        kind: (i % 2 === 1 ? "code" : "text") as "code" | "text",
        content: content.trim(),
      }))
      .filter((b) => b.content.length > 0);
  }

  function tokenize(text: string): { text: string; code: boolean }[] {
    return text.split("`").map((part, i) => ({ text: part, code: i % 2 === 1 }));
  }

  function nextTip() {
    if (tips.length <= 1) return;
    tipIndex = (tipIndex + 1) % tips.length;
  }
</script>

<aside class="flex h-full min-h-0 flex-col gap-3">
  <!-- Concept Documentation Panel -->
  <div
    class="flex min-h-0 flex-1 flex-col overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)]"
  >
    <div
      class="flex shrink-0 items-center justify-between border-b border-[var(--border)] bg-[var(--bg-card)] px-3.5 py-2.5"
    >
      <span class="font-mono text-[11px] font-bold tracking-widest text-[var(--accent-gold)] uppercase">
        Concept Docs
      </span>
      <div class="flex items-center gap-1 font-mono text-[10px]">
        {#each [["why", "Why"], ["how", "How"], ["hood", "Under the Hood"]] as [key, label] (key)}
          <button
            type="button"
            onclick={() => (activeSection = key as typeof activeSection)}
            class={[
              "cursor-pointer rounded px-2 py-0.5 transition",
              activeSection === key
                ? "bg-[var(--bg-panel)] font-semibold text-[var(--text-main)]"
                : "text-[var(--text-muted)] hover:text-[var(--text-main)]",
            ]}
          >
            {label}
          </button>
        {/each}
      </div>
    </div>

    <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-4 text-xs leading-relaxed">
      {#each parseBlocks(activeDocText) as block, i (i)}
        {#if block.kind === "code"}
          <pre
            class="overflow-x-auto rounded-md border border-[var(--border-soft)] bg-[var(--bg-editor)] p-3 font-mono text-[11px] leading-relaxed text-[#f5c97a]"
          >{block.content}</pre>
        {:else}
          <p class="whitespace-pre-line text-[var(--text-main)]/90">
            {#each tokenize(block.content) as seg}
              {#if seg.code}
                <code class="rounded bg-[var(--bg-root)] px-1 py-0.5 font-mono text-[11px] text-[var(--accent-gold)]">
                  {seg.text}
                </code>
              {:else}
                {seg.text}
              {/if}
            {/each}
          </p>
        {/if}
      {/each}
    </div>
  </div>

  <!-- Expanded Companion Panel -->
  <div
    class={[
      "flex h-48 shrink-0 flex-col overflow-hidden rounded-lg border bg-[var(--bg-panel)] transition-colors",
      mascotState === "happy" ? "border-[var(--border-ok)]" : "border-[var(--border)]",
    ]}
  >
    <div
      class="flex shrink-0 items-center justify-between border-b border-[var(--border-soft)] bg-[var(--bg-card)] px-3.5 py-2"
    >
      <div class="flex items-center gap-2">
        <span class="font-mono text-[11px] font-bold tracking-widest text-[var(--accent-gold)] uppercase">
          Companion
        </span>
        {#if store.result?.all_passed}
          <span class="rounded bg-[var(--bg-ok)] px-1.5 py-0.5 font-mono text-[10px] font-semibold text-[var(--accent-ok)]">
            MISSION COMPLETE
          </span>
        {:else if store.running}
          <span class="rounded bg-[var(--accent-gold)]/15 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-[var(--accent-gold)]">
            RUNNING
          </span>
        {:else}
          <span class="font-mono text-[10px] text-[var(--text-muted)]">
            TIP {tips.length > 0 ? `${tipIndex + 1}/${tips.length}` : ""}
          </span>
        {/if}
      </div>

      {#if tips.length > 1}
        <button
          type="button"
          onclick={nextTip}
          class="cursor-pointer font-mono text-[10.5px] text-[var(--accent-gold)] hover:underline"
        >
          Next tip →
        </button>
      {/if}
    </div>

    <div class="flex min-h-0 flex-1 items-center gap-4 p-3.5">
      <div
        class="flex h-24 w-24 shrink-0 items-center justify-center overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-root)] p-1.5"
      >
        {#if !mascotMissing}
          <img
            src={mascotSrc}
            alt={`Companion (${mascotState})`}
            onerror={() => (mascotMissing = true)}
            class="h-full w-full object-contain [image-rendering:pixelated]"
          />
        {:else}
          <span class="font-mono text-xs uppercase text-[var(--accent-gold)]">{mascotState}</span>
        {/if}
      </div>

      <div class="min-h-0 flex-1 self-stretch overflow-y-auto pr-1 text-xs leading-relaxed text-[var(--text-main)]/90">
        {#if store.result?.all_passed && store.current}
          All tests green (+{store.current.points} XP). {store.current.promotion}
        {:else if tips[tipIndex]}
          {#each tokenize(tips[tipIndex]) as seg}
            {#if seg.code}
              <code class="rounded bg-[var(--bg-root)] px-1 py-0.5 font-mono text-[11px] text-[var(--accent-gold)]">
                {seg.text}
              </code>
            {:else}
              {seg.text}
            {/if}
          {/each}
        {:else}
          Read the Concept Docs above and press Ctrl + Enter to run the mission tests.
        {/if}
      </div>
    </div>
  </div>
</aside>
