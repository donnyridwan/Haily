<!-- Confirm publishing a period. Unfilled rows are listed by name and are not published. -->
<template>
	<Modal v-model:open="open" :title="t('payroll.publish_title', { period })" :description="t('payroll.publish_text')">
		<div class="flex flex-col gap-3.5">
			<div class="grid grid-cols-2 divide-x divide-outline-gray-2 rounded border border-outline-gray-2">
				<div class="flex flex-col gap-1 px-3.5 py-3">
					<span class="text-xs text-ink-gray-5">{{ t('payroll.col_employees') }}</span>
					<span class="text-lg text-ink-gray-8">{{ filled }}</span>
				</div>
				<div class="flex min-w-0 flex-col gap-1 px-3.5 py-3">
					<span class="text-xs text-ink-gray-5">{{ t('payroll.total_paid') }}</span>
					<span class="truncate text-lg tabular-nums text-ink-gray-8">{{ formatRupiah(total) }}</span>
				</div>
			</div>
			<Alert v-if="unfilled.length" theme="amber" :description="t('payroll.publish_unfilled', { names: unfilled.join(', ') })" />
			<Checkbox v-model="notify" :label="t('payroll.publish_notify')" />
		</div>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" :loading="busy" :disabled="filled === 0" :label="t('payroll.publish_confirm', { n: filled })" @click="emit('confirm', notify)">
					<template #prefix><Icon name="send" :size="14" /></template>
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { Alert, Button, Checkbox } from 'frappe-ui';
import { Icon, Modal } from '#lib/components/index.js';
import { formatRupiah, t } from '#lib/i18n/index.js';

const open = defineModel<boolean>('open', { default: false });
defineProps<{ period: string; filled: number; total: number; unfilled: string[]; busy?: boolean }>();
const emit = defineEmits<{ confirm: [notify: boolean] }>();
const notify = ref(true);
</script>
