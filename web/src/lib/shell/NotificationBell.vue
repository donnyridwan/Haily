<!-- Notifications panel. Default trigger: bell with unread dot (phone header); the sidebar passes its own item. -->
<template>
	<Popover v-model:open="open" :side="side" :align="side === 'right' ? 'start' : 'end'" @open="onOpen">
		<template #trigger>
			<slot>
			<Button variant="ghost" :aria-label="notifications.unread ? t('notif.title_unread', { n: notifications.unread }) : t('notif.title')">
				<template #icon>
					<span class="relative grid">
						<Icon name="bell" :size="16" />
						<span v-if="notifications.unread" class="absolute -right-0.5 -top-0.5 size-2 rounded-full bg-surface-red-5"></span>
					</span>
				</template>
			</Button>
			</slot>
		</template>
		<template #default>
			<div class="flex max-h-[70vh] w-[min(380px,calc(100vw-24px))] flex-col" role="dialog" :aria-label="t('notif.title')">
				<div class="flex items-center gap-2 border-b border-outline-gray-1 px-3 py-2">
					<span class="flex-1 text-base-medium text-ink-gray-8">{{ t('notif.title') }}</span>
					<Button v-if="notifications.unread" variant="ghost" size="sm" :label="t('notif.mark_all')" @click="notifications.read()" />
				</div>
				<p v-if="notifications.rows.length === 0" class="px-3 py-8 text-center text-p-sm text-ink-gray-5">{{ t('notif.empty') }}</p>
				<ul v-else class="overflow-y-auto">
					<li v-for="n in shown" :key="n.id">
						<button type="button" :class="['flex w-full items-start gap-2.5 px-3 py-2.5 text-left hover:bg-surface-gray-2', !n.read_at && 'bg-surface-blue-1']" @click="openItem(n)">
							<span class="mt-0.5 grid size-7 shrink-0 place-items-center rounded bg-surface-gray-2 text-ink-gray-6"><Icon :name="ICON[n.kind] ?? 'bell'" :size="14" /></span>
							<span class="flex min-w-0 flex-1 flex-col gap-0.5">
								<span class="text-base text-ink-gray-8">{{ describe(n).title }}</span>
								<span v-if="describe(n).sub" class="text-sm text-ink-gray-5">{{ describe(n).sub }}</span>
							</span>
							<span class="flex shrink-0 flex-col items-end gap-1">
								<span class="text-xs text-ink-gray-5">{{ formatAge(n.created_at, session.tz) }}</span>
								<span v-if="!n.read_at" class="size-2 rounded-full bg-surface-blue-5" role="img" :aria-label="t('notif.unread')"></span>
							</span>
						</button>
					</li>
				</ul>
				<Button v-if="shown.length < notifications.rows.length" class="m-2" variant="ghost" :label="t('notif.see_all')" @click="all = true" />
			</div>
		</template>
	</Popover>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { useRouter } from 'vue-router';
import { Button, Popover } from 'frappe-ui';
import Icon from '#lib/components/Icon.vue';
import type { IconName } from '#lib/components/icons.js';
import { formatAge } from '#lib/format.js';
import { t } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import { describe, notifications, type Notification } from './notifications.js';

withDefaults(defineProps<{ side?: 'bottom' | 'right' }>(), { side: 'bottom' });
const router = useRouter();
const open = ref(false);
// The panel lists the latest five; "see all" shows the rest.
const all = ref(false);
const shown = computed(() => (all.value ? notifications.rows : notifications.rows.slice(0, 5)));
const ICON: Record<string, IconName> = {
	request_new: 'inbox',
	request_on_behalf: 'inbox',
	request_approved: 'circleCheck',
	request_rejected: 'circleX',
	request_cancelled: 'circleX',
	attendance_flagged: 'flag',
	attendance_corrected: 'clock',
	attendance_alfa: 'clock',
	contract_ending: 'file',
	probation_ending: 'clock',
	warning_issued: 'file',
	announcement: 'megaphone',
	policy_new: 'file',
	policy_updated: 'file',
	survey_open: 'message',
	payslip_published: 'wallet',
	payslip_corrected: 'wallet',
	admin_granted: 'shield'
};

function onOpen() {
	all.value = false;
	notifications.load();
}
async function openItem(n: Notification) {
	open.value = false;
	if (!n.read_at) notifications.read([n.id]);
	if (n.link) await router.push(n.link);
}
</script>
