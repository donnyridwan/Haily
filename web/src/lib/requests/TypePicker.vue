<!-- Choose what to request (09.16): four option cards that open the form. -->
<template>
	<div class="flex flex-col gap-2.5">
		<RouterLink
			v-for="o in options"
			:key="o.kind"
			:to="`/me/requests/new?kind=${o.kind}`"
			class="flex min-h-[66px] items-center gap-3 rounded-lg border border-outline-gray-2 p-3 hover:bg-surface-gray-1"
		>
			<span class="grid size-9 flex-none place-items-center rounded-lg bg-surface-gray-2 text-ink-gray-7"><Icon :name="o.icon" :size="18" /></span>
			<span class="flex min-w-0 flex-1 flex-col gap-0.5 text-left">
				<span class="text-base-medium text-ink-gray-8">{{ t(o.title) }}</span>
				<span class="text-p-sm text-ink-gray-5">{{ o.hint() }}</span>
			</span>
			<Icon name="chevronRight" :size="16" class="text-ink-gray-4" />
		</RouterLink>
	</div>
</template>

<script setup lang="ts">
import { RouterLink } from 'vue-router';
import { Icon, type IconName } from '#lib/components/index.js';
import { t } from '#lib/i18n/index.js';
import type { FormKind } from './types.js';

const props = withDefaults(defineProps<{ /** Leave days still free, for the leave hint. */ left?: number | null }>(), { left: null });

const options: { kind: FormKind; icon: IconName; title: string; hint: () => string }[] = [
	{ kind: 'leave', icon: 'sun', title: 'requests.pick.leave', hint: () => (props.left === null ? t('requests.pick.leave_hint_plain') : t('requests.pick.leave_hint', { n: props.left })) },
	{ kind: 'permit', icon: 'heart', title: 'requests.pick.permit', hint: () => t('requests.pick.permit_hint') },
	{ kind: 'overtime', icon: 'timer', title: 'requests.pick.overtime', hint: () => t('requests.pick.overtime_hint') },
	{ kind: 'reimbursement', icon: 'receipt', title: 'requests.pick.reimbursement', hint: () => t('requests.pick.reimbursement_hint') }
];
</script>
