<!-- Logo upload row: preview tile, file name + hint, replace and (optional) remove. -->
<template>
	<div :class="['flex items-center gap-3 rounded-lg p-3', dashed ? 'border border-dashed border-outline-gray-3' : 'border border-outline-gray-2']">
		<img v-if="src" class="size-12 flex-none rounded object-cover" :src="src" alt="" />
		<span v-else class="grid size-12 flex-none place-items-center rounded bg-surface-gray-3 text-lg-semibold text-ink-gray-7" aria-hidden="true">{{ initials(name || 'HAILY') }}</span>
		<span class="flex min-w-0 flex-1 flex-col gap-0.5">
			<span class="truncate text-base text-ink-gray-8">{{ filename || (src ? t('settings.business.logo_current') : t('settings.business.no_logo')) }}</span>
			<span class="text-sm text-ink-gray-5">{{ t('settings.business.logo_hint') }}</span>
			<ErrorMessage v-if="error" :message="tError(error)" />
		</span>
		<input ref="input" type="file" accept="image/png,image/jpeg" hidden @change="pick" />
		<Button :disabled="busy" :label="src ? t('settings.business.logo_replace') : t('settings.business.logo_upload')" @click="input?.click()">
			<template #prefix><Icon name="upload" /></template>
		</Button>
		<Button v-if="src && removable" variant="ghost" :disabled="busy" :aria-label="t('settings.business.logo_remove')" @click="emit('remove')">
			<template #icon><Icon name="trash" /></template>
		</Button>
	</div>
</template>

<script setup lang="ts">
import { ref, useTemplateRef } from 'vue';
import { Button, ErrorMessage } from 'frappe-ui';
import Icon from '#lib/components/Icon.vue';
import { t, tError } from '#lib/i18n/index.js';
import { initials } from '#lib/session.js';

withDefaults(
	defineProps<{
		src: string | null;
		/** Business name, for initials when there is no logo. */
		name: string;
		filename?: string | null;
		dashed?: boolean;
		busy?: boolean;
		/** Show the remove button (listen to `remove`). */
		removable?: boolean;
	}>(),
	{ dashed: false, busy: false, removable: false }
);
const emit = defineEmits<{ file: [file: File]; remove: [] }>();
const input = useTemplateRef<HTMLInputElement>('input');
const error = ref<string | null>(null);
const MAX = 2 * 1024 * 1024;

function pick(e: Event) {
	const el = e.currentTarget as HTMLInputElement;
	const file = el.files?.[0];
	el.value = '';
	if (!file) return;
	error.value = null;
	if (!/^image\/(png|jpeg)$/.test(file.type)) error.value = 'upload.bad_type';
	else if (file.size > MAX) error.value = 'upload.too_large';
	else emit('file', file);
}
</script>
