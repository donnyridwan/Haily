<!-- Optional proof file (image or PDF) for correction and data-change requests. -->
<template>
	<div class="flex flex-col gap-1.5">
		<span class="text-sm leading-tighter text-ink-gray-6">{{ label }} <span v-if="optional" class="text-ink-gray-4">{{ t('common.optional') }}</span></span>
		<input ref="input" class="sr-only" type="file" accept="image/*,application/pdf" :aria-label="label" tabindex="-1" @change="pick" />
		<div v-if="file" class="flex h-[62px] items-center gap-2.5 rounded border border-outline-gray-2 p-2.5">
			<span class="grid size-10 flex-none place-items-center overflow-hidden rounded-sm bg-surface-gray-2 text-ink-gray-5">
				<img v-if="url" :src="url" alt="" class="h-full w-full object-cover" />
				<Icon v-else name="file" :size="18" />
			</span>
			<span class="flex min-w-0 flex-1 flex-col">
				<span class="truncate text-base text-ink-gray-8">{{ file.name }}</span>
				<span class="text-sm text-ink-gray-5">{{ fileSize(file.size) }}</span>
			</span>
			<Button variant="ghost" :aria-label="t('requests.form.remove_file')" @click="file = null">
				<template #icon><Icon name="x" /></template>
			</Button>
		</div>
		<button v-else type="button" class="flex h-11 w-full items-center justify-center gap-1.5 rounded border border-dashed border-outline-gray-3 text-sm text-ink-gray-5 hover:bg-surface-gray-1" @click="input?.click()">
			<Icon name="paperclip" />
			<span>{{ t('requests.form.add_file') }}</span>
		</button>
	</div>
</template>

<script setup lang="ts">
import { onBeforeUnmount, ref, useTemplateRef, watch } from 'vue';
import { Button } from 'frappe-ui';
import Icon from '#lib/components/Icon.vue';
import { t } from '#lib/i18n/index.js';
import { fileSize } from './logic.js';

const file = defineModel<File | null>('file', { default: null });
withDefaults(defineProps<{ label: string; optional?: boolean }>(), { optional: true });
const input = useTemplateRef<HTMLInputElement>('input');
const url = ref<string | null>(null);

watch(
	file,
	(f) => {
		if (url.value) URL.revokeObjectURL(url.value);
		url.value = f && f.type.startsWith('image/') ? URL.createObjectURL(f) : null;
	},
	{ immediate: true }
);
onBeforeUnmount(() => url.value && URL.revokeObjectURL(url.value));

function pick(e: Event) {
	const el = e.currentTarget as HTMLInputElement;
	const f = el.files?.[0];
	if (f) file.value = f;
	el.value = '';
}
</script>
