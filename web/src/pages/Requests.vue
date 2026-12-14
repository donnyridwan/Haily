<!--
  Admin requests inbox (05.1–05.6, phone 10.3–10.4): pending/done tabs, type and
  location filters, list + detail. `?id=` opens one request (notifications link here).
-->
<template>
	<PageHeader :title="t('nav.requests')" :count="pendingTotal || undefined" :back="showList ? undefined : '/requests'">
		<Button v-if="laptop" variant="solid" @click="createOpen = true">
			<template #prefix><Icon name="plus" /></template>
			{{ t('requests.create') }}
		</Button>
		<Button v-else-if="showList" variant="ghost" :aria-label="t('requests.create')" @click="createOpen = true">
			<template #icon><Icon name="plus" /></template>
		</Button>
	</PageHeader>

	<ListPage>
		<template v-if="showList" #toolbar>
			<TabButtons :model-value="tab" @update:model-value="pickTab" :options="tabs" />
		</template>
		<template v-if="showList" #filters>
			<template v-if="laptop">
				<Select class="w-40" :model-value="kind || null" :placeholder="t('requests.filter_type')" :options="kindOptions" :empty-text="t('common.no_results')" @update:model-value="(v) => (kind = (v ?? '') as Kind | '')">
					<template #prefix><Icon name="layers" :size="14" class="text-ink-gray-5" /></template>
				</Select>
				<Select
					v-if="locations.length > 1"
					class="w-44"
					:model-value="locationId || null"
					:placeholder="t('common.location')"
					:options="locationOptions"
					:empty-text="t('common.no_results')"
					@update:model-value="(v) => (locationId = v ? Number(v) : '')"
				>
					<template #prefix><Icon name="mapPin" :size="14" class="text-ink-gray-5" /></template>
				</Select>
			</template>
			<Button v-if="tab === 'done' && inbox && inbox.unpaid_reimbursements > 0" :variant="unpaidOnly ? 'solid' : 'outline'" :aria-pressed="unpaidOnly" @click="unpaidOnly = !unpaidOnly">
				<template #prefix><Icon name="wallet" :size="14" /></template>
				{{ t('requests.filter_unpaid', { n: inbox.unpaid_reimbursements }) }}
			</Button>
		</template>

		<div v-if="loadError" class="flex flex-col items-center gap-3 px-4 py-16 text-center">
			<ErrorMessage :message="tError(loadError)" />
			<Button variant="subtle" @click="reloadInbox">{{ t('common.retry') }}</Button>
		</div>
		<p v-else-if="!inbox" class="px-4 py-16 text-center text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<div v-else-if="rows.length === 0 && urlId === null" class="grid place-items-center px-5 py-16">
			<div v-if="tab === 'pending' && !filtered" class="flex flex-col items-center gap-3 text-center">
				<span class="grid size-[52px] place-items-center rounded-xl bg-surface-green-2 text-ink-green-7"><Icon name="circleCheck" :size="24" /></span>
				<p class="text-lg-semibold text-ink-gray-8">{{ t('requests.empty_title') }}</p>
				<p class="max-w-[380px] text-p-base text-ink-gray-6">{{ t('requests.empty_text') }}</p>
				<Button variant="subtle" @click="tab = 'done'">
					<template #prefix><Icon name="history" /></template>
					{{ t('requests.view_done') }}
				</Button>
			</div>
			<Empty v-else :title="filtered ? t('requests.empty_filtered') : t('requests.empty_done')" />
		</div>
		<div v-else class="flex min-h-full">
			<div v-if="showList" class="min-w-0 flex-1 border-outline-gray-1 md:w-[400px] md:flex-none md:border-r">
				<List :columns="['auto', 'minmax(0,1fr)']" class="list-row-px-4 md:list-row-px-5" :aria-label="t('nav.requests')">
					<ListRows v-slot="{ item: r }" :items="rows">
						<ListRow class="!items-start py-3" :class="laptop && r.id === currentId ? 'bg-surface-gray-2' : 'hover:bg-surface-gray-1'">
							<button type="button" class="absolute inset-0" :aria-label="r.employee_name" :aria-current="r.id === currentId || undefined" @click="open(r.id)" />
							<ListCell><Avatar :name="r.employee_name" :src="photo(r)" size="lg" /></ListCell>
							<ListCell class="flex-col !items-stretch gap-0.5">
								<span class="flex items-baseline gap-1.5">
									<span class="min-w-0 flex-1 truncate text-base-medium text-ink-gray-8">{{ r.employee_name }}</span>
									<span class="flex-none text-xs text-ink-gray-5">{{ formatAge(r.created_at, session.tz) }}</span>
								</span>
								<span class="truncate text-base text-ink-gray-7">{{ requestTitle(r) }}</span>
								<span v-if="summaries.get(r.id)?.text" class="flex items-center gap-1.5 truncate text-sm" :class="summaries.get(r.id)?.warn ? 'text-ink-amber-7' : 'text-ink-gray-5'">
									<Icon v-if="summaries.get(r.id)?.warn" name="triangle" :size="14" class="flex-none" />
									<span class="truncate">{{ summaries.get(r.id)?.text }}</span>
								</span>
								<span class="flex items-center gap-1.5 pt-1">
									<StatusBadge :tone="kindTone(r)" :label="kindLabel(r)" />
									<span class="flex-1" />
									<span v-if="r.status === 'pending'" class="relative flex gap-1.5">
										<Button size="sm" variant="subtle" :disabled="busy" @click="reject(r)">{{ t('requests.reject') }}</Button>
										<Button size="sm" variant="solid" :disabled="busy" @click="approve(r)">{{ t('requests.approve') }}</Button>
									</span>
									<StatusBadge v-else-if="!laptop" :tone="requestTone(r.status)" :label="t(`status.${r.status}`)" />
								</span>
							</ListCell>
						</ListRow>
					</ListRows>
				</List>
			</div>
			<!-- shortcut: 49px = ListPage toolbar, 132px = header + toolbar + footer; measure again if those change. -->
			<section v-if="showDetail" class="min-w-0 flex-1 md:sticky md:top-[49px] md:max-h-[calc(100dvh-132px)] md:self-start md:overflow-y-auto" aria-live="polite">
				<RequestDetail
					v-if="detail"
					:detail="detail"
					:leave-types="leaveTypes"
					:busy="busy"
					:location="byEmployee.get(detail.employee_id)?.location_name ?? null"
					@approve="detail && approve(detail)"
					@reject="detail && reject(detail)"
					@cancel="detail && reject(detail, true)"
					@paid="setPaid"
				/>
				<div v-else-if="detailError" class="px-5 py-6"><ErrorMessage :message="detailError" /></div>
				<p v-else-if="currentId !== null" class="px-5 py-6 text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
			</section>
		</div>

		<template v-if="showList && inbox && rows.length" #footer>{{ t('ui2_requests.count', { n: rows.length }) }}</template>
	</ListPage>

	<RejectDialog v-model:open="rejectOpen" :row="rejectRow" :cancel="cancelMode" @done="onRejected" />
	<CreateDialog v-model:open="createOpen" :employees="employees" :leave-types="leaveTypes" :categories="categories" @saved="onCreated" />
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { Button, ErrorMessage, Select, TabButtons } from 'frappe-ui';
import { List, ListCell, ListRow, ListRows } from 'frappe-ui/list';
import { get, post, qs, ApiError } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Avatar, Empty, Icon, StatusBadge, requestTone, toast } from '#lib/components/index.js';
import { formatAge } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import CreateDialog from '#lib/requests/CreateDialog.vue';
import RejectDialog from '#lib/requests/RejectDialog.vue';
import RequestDetail from '#lib/requests/RequestDetail.vue';
import { ListPage } from '#lib/layout/index.js';
import { inboxSummary, kindLabel, kindTone, requestTitle } from '#lib/requests/logic.js';
import { KINDS, type Category, type Inbox, type Kind, type LeaveType, type PickEmployee, type RequestDetail as Detail, type RequestRow } from '#lib/requests/types.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { counts } from '#lib/shell/counts.js';
import { viewport } from '#lib/viewport.js';

type Employee = PickEmployee & { location_id: number; location_name: string };

const route = useRoute();
const router = useRouter();
const laptop = computed(() => !viewport.phone);

const tab = ref<'pending' | 'done'>('pending');
const kind = ref<Kind | ''>('');
const locationId = ref<number | ''>('');
const unpaidOnly = ref(false);

const { data: inbox, error: loadError, reload: reloadInbox } = useGet<Inbox>(() => `/requests${qs({ status: tab.value === 'pending' ? 'pending' : 'all', kind: kind.value, limit: 500 })}`);
const employees = ref<Employee[]>([]);
const leaveTypes = ref<LeaveType[]>([]);
const categories = ref<Category[]>([]);

const detail = ref<Detail | null>(null);
const detailError = ref('');
const busy = ref(false);
const rejectOpen = ref(false);
const cancelMode = ref(false);
const rejectRow = ref<RequestRow | null>(null);
const createOpen = ref(false);

const urlId = computed(() => Number(route.query.id) || null);
const byEmployee = computed(() => new Map(employees.value.map((e) => [e.id, e])));
const locations = computed(() => [...new Map(employees.value.map((e) => [e.location_id, e.location_name])).entries()]);
const pendingTotal = computed(() => Object.values(inbox.value?.pending ?? {}).reduce((a, b) => a + (b ?? 0), 0));

const tabs = computed(() => [
	{ value: 'pending', label: pendingTotal.value ? `${t('requests.tab_pending')} ${pendingTotal.value}` : t('requests.tab_pending') },
	{ value: 'done', label: t('requests.tab_done') }
]);
const kindOptions = computed(() => [{ value: '', label: t('common.all') }, ...KINDS.map((k) => ({ value: k, label: t(`request_kind.${k}`) }))]);
const locationOptions = computed(() => [{ value: '', label: t('common.all') }, ...locations.value.map(([value, label]) => ({ value, label }))]);

const rows = computed(() =>
	(inbox.value?.rows ?? []).filter(
		(r) =>
			(tab.value === 'pending' ? r.status === 'pending' : r.status !== 'pending') &&
			(locationId.value === '' || byEmployee.value.get(r.employee_id)?.location_id === locationId.value) &&
			(!unpaidOnly.value || tab.value !== 'done' || (r.kind === 'reimbursement' && r.status === 'approved' && !r.paid_at))
	)
);
const summaries = computed(() => new Map(rows.value.map((r) => [r.id, inboxSummary(r)])));
const filtered = computed(() => kind.value !== '' || locationId.value !== '' || unpaidOnly.value);
/** Laptop shows the first request when none is chosen; phone shows the list. */
const currentId = computed(() => urlId.value ?? (laptop.value ? (rows.value[0]?.id ?? null) : null));
const showList = computed(() => laptop.value || urlId.value === null);
const showDetail = computed(() => laptop.value || urlId.value !== null);

let firstDetail = true;
async function loadDetail(id: number) {
	try {
		const d = await get<Detail>(`/requests/${id}`);
		if (currentId.value !== id) return;
		detail.value = d;
		detailError.value = '';
		// Opened from a notification for a request that is already decided: show the Done tab.
		if (firstDetail && urlId.value === id && d.status !== 'pending' && tab.value === 'pending') tab.value = 'done';
	} catch (e) {
		detail.value = null;
		detailError.value = tError(e instanceof ApiError ? e.code : null);
	} finally {
		firstDetail = false;
	}
}

watch(
	currentId,
	(id) => {
		if (id === null) {
			detail.value = null;
			return;
		}
		if (detail.value?.id !== id) detail.value = null;
		loadDetail(id);
	},
	{ immediate: true }
);
/** A tab the admin picks starts from its list (the switch made for a notification link keeps the request). */
function pickTab(value: string | number) {
	tab.value = value as typeof tab.value;
	if (urlId.value !== null) router.replace('/requests');
}

onMounted(async () => {
	const [emps, lts, cats] = await Promise.allSettled([
		get<Employee[]>('/employees?status=all'),
		get<LeaveType[]>('/leave-types'),
		get<Category[]>('/reimbursement-categories')
	]);
	if (emps.status === 'fulfilled') employees.value = emps.value;
	if (lts.status === 'fulfilled') leaveTypes.value = lts.value;
	if (cats.status === 'fulfilled') categories.value = cats.value;
});

function open(id: number) {
	const to = { path: '/requests', query: { id } };
	if (laptop.value) router.replace(to);
	else router.push(to);
}

async function refresh() {
	await reloadInbox();
	if (currentId.value !== null) await loadDetail(currentId.value);
	counts.load();
}

async function approve(row: { id: number }) {
	busy.value = true;
	try {
		await post(`/requests/${row.id}/approve`, {});
		toast.show(t('requests.approved_toast'));
		await refresh();
	} catch (e) {
		toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
	} finally {
		busy.value = false;
	}
}

function reject(row: RequestRow, cancel = false) {
	rejectRow.value = row;
	cancelMode.value = cancel;
	rejectOpen.value = true;
}

function onRejected() {
	toast.show(t(cancelMode.value ? 'requests.cancelled_toast' : 'requests.rejected_toast'));
	refresh();
}

function onCreated(id: number) {
	refresh();
	open(id);
}

async function setPaid(paid: boolean) {
	if (!detail.value) return;
	busy.value = true;
	try {
		await post(`/requests/${detail.value.id}/paid`, { paid });
		toast.show(paid ? t('requests.paid_toast') : t('requests.unpaid_toast'));
		await refresh();
	} catch (e) {
		toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
	} finally {
		busy.value = false;
	}
}

const photo = (r: RequestRow) => (r.has_photo ? `/api/v1/employees/${r.employee_id}/photo` : null);
</script>
