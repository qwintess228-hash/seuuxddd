<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { EditorView, basicSetup } from "codemirror";
import { css } from "@codemirror/lang-css";
import { oneDark } from "@codemirror/theme-one-dark";
import { Check, RotateCcw } from "lucide-vue-next";

const props = defineProps<{ modelValue: string }>();
const emit = defineEmits<{ "update:modelValue": [string] }>();
const host = ref<HTMLDivElement | null>(null);
let view: EditorView | null = null;

const starter = `/* seuuxd launcher Custom CSS */
.bento {
  /* border-radius: 28px; */
}
.glass {
  /* background: rgba(20, 24, 38, .65); */
}`;

onMounted(() => {
  if (!host.value) return;
  view = new EditorView({
    parent: host.value,
    doc: props.modelValue || starter,
    extensions: [
      basicSetup,
      css(),
      oneDark,
      EditorView.updateListener.of((update) => {
        if (update.docChanged) emit("update:modelValue", update.state.doc.toString());
      }),
      EditorView.theme({
        "&": { height: "100%", fontSize: "13px", background: "transparent" },
        ".cm-scroller": { fontFamily: "JetBrains Mono, Consolas, monospace", overflow: "auto" },
        ".cm-gutters": { background: "transparent", border: "none" }
      })
    ]
  });
});
watch(() => props.modelValue, (value) => {
  if (!view || view.state.doc.toString() === value) return;
  view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: value } });
});
onBeforeUnmount(() => view?.destroy());
</script>

<template>
  <div class="rounded-2xl overflow-hidden border border-edge/50 bg-black/30 h-[360px]">
    <div ref="host" class="h-full" />
  </div>
</template>
