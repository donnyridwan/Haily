<!-- "Pengajuan menunggu" with quick approve / reject (reject asks for an optional reason). -->
<template>
	<section class="overflow-hidden rounded-lg border border-outline-gray-2 bg-surface-base">
		<header class="flex h-12 items-center gap-2 border-b border-outline-gray-1 px-4">
			<Icon name="inbox" class="text-ink-gray-6" />
			<h2 class="text-base-medium text-ink-gray-8">{{ t('home.pending_title') }}</h2>
			<Badge v-if="total" theme="gray" :label="String(total)" />
			<span class="flex-1" />
			<RouterLink to="/requests" class="flex items-center gap-0.5 text-sm font-medium text-ink-gray-7 hover:text-ink-gray-9">
				{{ t('home.inbox') }}<Icon name="chevronRight" :size="14" />
			</RouterLink>
		</header>
		<p v-if="!visible.length" class="p-4 text-base text-ink-gray-5">{{ t('home.no_pending') }}</p>
		<template v-else>
			<ul class="divide-y divide-outline-gray-1">
				<li v-for="r in visible" :key="r.id" class="flex min-h-16 items-center gap-2.5 px-4 py-2.5">
					<Avatar :name="r.employee_name" :src="r.has_photo ? `/api/v1/employees/${r.employee_id}/photo` : null" />
					<RouterLink to="/requests" class="flex min-w-0 flex-1 flex-col gap-0.5">
						<span class="truncate text-base text-ink-gray-8"><span class="font-medium">{{ r.employee_name }}</span> · {{ requestTitle(r) }}</span>
						<span class="truncate text-sm text-ink-gray-6">{{ r.reason || '–' }}</span>
					</RouterLink>
					<span class="flex-none text-xs text-ink-gray-5">{{ formatAge(r.created_at, session.tz) }}</span>
					<Button
						variant="outline"
						:aria-label="t('home.reject_label', { name: r.employee_name })"
						:title="t('home.reject')"
						:disabled="busy === r.id"
						@click="askReject(r)"
					>
						<template #icon><Icon name="x" :size="15" /></template>
					</Button>
					<Button
						variant="solid"
						:aria-label="t('home.approve_label', { name: r.employee_name })"
						:title="t('home.approve')"
						:loading="busy === r.id"
						@click="decide(r, true)"
					>
						<template #icon><Icon name="check" :size="15" /></template>
					</Button>
				</li>
			</ul>
			<RouterLink v-if="more > 0" to="/requests" class="block border-t border-outline-gray-1 bg-surface-gray-1 px-4 py-4 text-center text-sm text-ink-gray-5 hover:text-ink-gray-7">
				{{ rest.length ? t('home.more_requests', { n: more, list: rest.map(requestShort).join(', ') }) : t('home.more_requests_plain', { n: more }) }}
			</RouterLink>
		</template>
	</section>

	<Modal v-model:open="rejectOpen" size="md" :title="rejecting ? t('home.reject_title', { name: rejecting.employee_name }) : ''" :description="rejecting ? requestTitle(rejecting) : undefined">
		<Textarea v-model="note" :label="`${t('home.reject_reason')} ${t('common.optional')}`" :description="t('home.reject_help')" :rows="3" maxlength="500" />
		<template #actions>
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="rejectOpen = false" />
				<Button variant="solid" theme="red" :loading="busy !== null" :label="t('home.reject')" @click="rejecting && decide(rejecting, false, note)">
					<template #prefix><Icon name="x" :size="14" /></template>
				</Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { RouterLink } from 'vue-router';
import { Badge, Button, Textarea } from 'frappe-ui';
import { ApiError, post } from '#lib/api/client.js';
import { Avatar, Icon, Modal, toast } from '#lib/components/index.js';
import { formatAge } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import { requestShort, requestTitle } from './request.js';
import type { RequestRow } from './types.js';

const props = withDefaults(defineProps<{ rows: RequestRow[]; total: number; shown?: number }>(), { shown: 3 });
const emit = defineEmits<{ change: [] }>();

const visible = computed(() => props.rows.slice(0, props.shown));
const rest = computed(() => props.rows.slice(props.shown));
const more = computed(() => Math.max(0, props.total - visible.value.length));

const busy = ref<number | null>(null);
const rejecting = ref<RequestRow | null>(null);
const rejectOpen = ref(false);
const note = ref('');

async function decide(r: RequestRow, approve: boolean, reason?: string) {
	busy.value = r.id;
	try {
		await post(`/requests/${r.id}/${approve ? 'approve' : 'reject'}`, { note: reason?.trim() || null });
		toast.show(t(approve ? 'home.approved' : 'home.rejected', { name: r.employee_name }), 'ok');
		rejectOpen.value = false;
		emit('change');
	} catch (e) {
		toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
	} finally {
		busy.value = null;
	}
}

function askReject(r: RequestRow) {
	rejecting.value = r;
	note.value = '';
	rejectOpen.value = true;
}
</script>
