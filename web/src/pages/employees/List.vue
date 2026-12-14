<!-- Employees list (03.1, 03.2; phone 10.2) with the add-employee dialog (03.3) and invite link (03.4). -->
<template>
	<PageHeader :title="t('employees.title')" :count="rows ? activeCount : undefined">
		<Button v-if="viewport.phone" variant="ghost" :aria-label="t('employees.add')" @click="addOpen = true">
			<template #icon><Icon name="userPlus" :size="18" /></template>
		</Button>
		<Button v-else variant="solid" @click="addOpen = true">
			<template #prefix><Icon name="userPlus" :size="14" /></template>
			{{ t('employees.add') }}
		</Button>
	</PageHeader>

	<ListPage>
		<template #toolbar>
			<TabButtons v-model="filter.status" :class="viewport.phone ? 'w-full' : ''" :fluid="viewport.phone" :aria-label="t('employees.title')" :options="statusOptions">
				<template #suffix="{ button }">
					<span class="text-ink-gray-5">{{ button.value === 'active' ? activeCount : inactiveCount }}</span>
				</template>
			</TabButtons>
			<TextInput v-model="filter.q" type="search" class="max-md:w-full md:w-56" :placeholder="t('employees.search')" :aria-label="t('employees.search')">
				<template #prefix><Icon name="search" :size="14" class="text-ink-gray-5" /></template>
				<template v-if="viewport.phone" #suffix>
					<button type="button" class="grid place-items-center text-ink-gray-5" :aria-label="t('employees.sort')" :aria-expanded="showFilters" @click="showFilters = !showFilters">
						<Icon name="filter" :size="15" />
					</button>
				</template>
			</TextInput>
		</template>
		<template v-if="!viewport.phone || showFilters" #filters>
			<div class="grid grid-cols-2 gap-2 max-md:w-full md:flex">
				<Select v-model="locationFilter" class="md:w-44" :aria-label="t('employees.filter_location')" :options="locationOptions" :empty-text="t('common.no_results')" />
				<Select v-model="typeFilter" class="md:w-44" :aria-label="t('employees.filter_type')" :options="typeOptions" :empty-text="t('common.no_results')" />
				<Select v-model="filter.sort" class="col-span-2 md:w-40" :aria-label="t('employees.sort')" :options="sortOptions" :empty-text="t('common.no_results')" />
			</div>
		</template>

		<div v-if="error || !rows || !visible.length" class="grid min-h-80 place-items-center p-4">
			<LoadError v-if="error" :code="error" @retry="load" />
			<p v-else-if="!rows" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
			<Empty v-else-if="!rows.length" icon="users" :title="t('employees.empty_title')" :text="t('employees.empty_text')">
				<Button variant="solid" class="mt-2" @click="addOpen = true">
					<template #prefix><Icon name="userPlus" :size="14" /></template>
					{{ t('employees.add') }}
				</Button>
			</Empty>
			<Empty v-else-if="filtered" icon="search" :title="t('employees.no_match')" :text="t('employees.no_match_text')" />
			<Empty v-else icon="userX" :title="t('employees.empty_inactive')" :text="t('employees.empty_inactive_text')" />
		</div>

		<!-- Phone: one divided list (name, position · location, one status word). -->
		<ul v-else-if="viewport.phone" class="divide-y divide-outline-gray-1">
			<li v-for="r in visible" :key="r.id">
				<RouterLink :to="`/employees/${r.id}`" class="flex items-center gap-3 px-4 py-2.5 hover:bg-surface-gray-2">
					<Avatar :name="r.name" :src="photo(r)" size="md" />
					<span class="flex min-w-0 flex-1 flex-col gap-0.5">
						<span class="truncate text-base-medium text-ink-gray-8">{{ r.name }}</span>
						<span class="truncate text-sm text-ink-gray-5">{{ r.position }} · {{ r.location_name }}</span>
					</span>
					<StatusBadge v-bind="phoneBadge(r)" />
				</RouterLink>
			</li>
		</ul>

		<!-- Laptop: table grouped per location. -->
		<List v-else class="list-row-px-5" :columns="['minmax(0,1fr)', '136px', '126px', '140px', '186px', '150px', '32px']">
			<ListHeader>
				<ListHeaderCell>{{ t('employees.col.name') }}</ListHeaderCell>
				<ListHeaderCell>{{ t('employees.col.position') }}</ListHeaderCell>
				<ListHeaderCell>{{ t('employees.col.type') }}</ListHeaderCell>
				<ListHeaderCell>{{ t('employees.col.join_date') }}</ListHeaderCell>
				<ListHeaderCell>{{ t('employees.col.contract') }}</ListHeaderCell>
				<ListHeaderCell>{{ t('employees.col.account') }}</ListHeaderCell>
				<ListHeaderCell><span class="sr-only">{{ t('employees.detail.more') }}</span></ListHeaderCell>
			</ListHeader>
			<ListGroup v-for="g in groups" :key="g.id" :label="g.name">
				<template #label>
					<button type="button" class="flex h-8 w-full items-center gap-2 px-3 text-ink-gray-6" :aria-expanded="!collapsed[g.id]" :aria-label="t('employees.group_toggle', { name: g.name })" @click="collapsed[g.id] = !collapsed[g.id]">
						<Icon :name="collapsed[g.id] ? 'chevronRight' : 'chevronDown'" :size="14" />
						<Icon name="building" :size="14" />
						<span class="text-sm-medium text-ink-gray-7">{{ g.name }}</span>
						<span class="text-sm text-ink-gray-5">{{ g.rows.length }}</span>
					</button>
				</template>
				<template v-if="!collapsed[g.id]">
					<ListRow v-for="r in g.rows" :key="r.id" class="h-12 hover:bg-surface-gray-1">
						<ListCell class="gap-2">
							<Avatar :name="r.name" :src="photo(r)" size="sm" />
							<RouterLink :to="`/employees/${r.id}`" class="truncate text-base text-ink-gray-8 after:absolute after:inset-0 hover:underline">{{ r.name }}</RouterLink>
						</ListCell>
						<ListCell class="truncate text-base text-ink-gray-7">{{ r.position }}</ListCell>
						<ListCell><StatusBadge :tone="typeTone(r.employment_type)" :label="typeLabel(r.employment_type)" /></ListCell>
						<ListCell class="gap-1.5 text-base text-ink-gray-7"><Icon name="calendar" :size="14" class="text-ink-gray-5" />{{ formatDate(r.join_date) }}</ListCell>
						<ListCell class="text-base">
							<span v-if="contractWarning(r)" class="inline-flex items-center gap-1.5 truncate text-ink-amber-7"><Icon name="triangle" :size="14" />{{ contractWarning(r) }}</span>
							<span v-else-if="r.contract_end" class="truncate text-ink-gray-7">{{ t('employees.contract_until', { date: formatDate(r.contract_end) }) }}</span>
							<span v-else class="text-ink-gray-4">–</span>
						</ListCell>
						<ListCell><StatusBadge v-bind="accountBadge(r)" /></ListCell>
						<ListCell class="justify-end"><Menu :label="t('employees.row_menu', { name: r.name })" :items="menuFor(r)" /></ListCell>
					</ListRow>
				</template>
			</ListGroup>
		</List>

		<template v-if="rows?.length" #footer>{{ t('ui2_employees.count', { n: visible.length }) }}</template>
	</ListPage>

	<AddEmployeePanel v-model:open="addOpen" :locations="locations ?? []" @created="(r) => (load(), r.invite && showLink(r.name, r.invite))" />
	<LinkDialog v-model:open="linkOpen" :link="link" :name="linkName" />
	<OffboardDialog v-model:open="offboardOpen" :employee="target" @done="load" />
</template>

<script setup lang="ts">
import { computed, reactive, ref } from 'vue';
import { RouterLink, useRouter } from 'vue-router';
import { Button, Select, TabButtons, TextInput } from 'frappe-ui';
import { List, ListCell, ListGroup, ListHeader, ListHeaderCell, ListRow } from 'frappe-ui/list';
import { post } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Avatar, Empty, Icon, StatusBadge, toast, type BadgeTone } from '#lib/components/index.js';
import { ListPage } from '#lib/layout/index.js';
import AddEmployeePanel from '#lib/employees/AddEmployeePanel.vue';
import { accountBadge, createLink, errorOf, today, typeLabel, typeTone } from '#lib/employees/labels.js';
import LinkDialog from '#lib/employees/LinkDialog.vue';
import { contractState, filterEmployees, groupByLocation, type ListFilter } from '#lib/employees/logic.js';
import Menu, { type MenuItem } from '#lib/employees/Menu.vue';
import OffboardDialog from '#lib/employees/OffboardDialog.vue';
import { EMPLOYMENT_TYPES, type EmployeeRow, type LinkCreated, type Location } from '#lib/employees/types.js';
import { formatDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import LoadError from '#lib/settings/LoadError.vue';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';

const router = useRouter();
const { data: rows, error, reload: load } = useGet<EmployeeRow[]>('/employees?status=all');
const { data: locations } = useGet<Location[]>('/locations');

const filter = reactive<ListFilter>({ q: '', status: 'active', location: null, type: '', sort: 'name' });
const collapsed = reactive<Record<number, boolean>>({});
const showFilters = ref(false);
const addOpen = ref(false);
const linkOpen = ref(false);
const link = ref<LinkCreated | null>(null);
const linkName = ref('');
const offboardOpen = ref(false);
const target = ref<EmployeeRow | null>(null);

const now = today();
const activeCount = computed(() => (rows.value ?? []).filter((r) => r.active).length);
const inactiveCount = computed(() => (rows.value?.length ?? 0) - activeCount.value);
const visible = computed(() => filterEmployees(rows.value ?? [], filter));
const groups = computed(() => groupByLocation(visible.value));
const filtered = computed(() => !!filter.q.trim() || filter.location !== null || !!filter.type);

const statusOptions = computed(() => [
	{ value: 'active', label: t('employees.tab_active') },
	{ value: 'inactive', label: t('employees.tab_inactive') }
]);
// frappe Select cannot hold an empty value: "all" stands for no filter.
const locationFilter = computed({
	get: () => filter.location ?? 'all',
	set: (v: string | number) => (filter.location = v === 'all' ? null : Number(v))
});
const typeFilter = computed({ get: () => filter.type || 'all', set: (v: string) => (filter.type = v === 'all' ? '' : v) });
const locationOptions = computed(() => [
	{ value: 'all', label: `${t('employees.filter_location')}: ${t('common.all')}` },
	...(locations.value ?? []).map((l) => ({ value: l.id, label: l.name }))
]);
const typeOptions = computed(() => [{ value: 'all', label: `${t('employees.filter_type')}: ${t('common.all')}` }, ...EMPLOYMENT_TYPES.map((v) => ({ value: v as string, label: typeLabel(v) }))]);
const sortOptions = computed(() => (['name', 'join_new', 'join_old'] as const).map((v) => ({ value: v, label: t(`employees.sort_${v}`) })));

const photo = (r: EmployeeRow) => (r.has_photo ? `/api/v1/employees/${r.id}/photo` : null);

/** Contract column warning: ending within 30 days, or already ended (active employees only). */
function contractWarning(r: EmployeeRow): string | null {
	const c = contractState(r.contract_end, now);
	if (!c || !r.active || !(c.soon || c.ended)) return null;
	return c.ended ? t('employees.contract_ended', { date: formatDate(r.contract_end) }) : t('employees.contract_ends_in', { n: c.days });
}

/** Phone badge: contract ending first, then an active SP, then the account state, then the job type. */
function phoneBadge(r: EmployeeRow): { tone: BadgeTone; label: string } {
	const c = contractState(r.contract_end, now);
	if (r.active && c?.ended) return { tone: 'red', label: t('employees.contract_over') };
	if (r.active && c?.soon) return { tone: 'red', label: t('employees.contract_short', { n: c.days }) };
	if (r.active && r.active_warning) return { tone: 'amber', label: t('employees.warnings.active_badge', { n: r.active_warning }) };
	if (!r.active || !r.has_password) return accountBadge(r);
	return { tone: typeTone(r.employment_type), label: typeLabel(r.employment_type) };
}

function showLink(name: string, l: LinkCreated) {
	linkName.value = name;
	link.value = l;
	linkOpen.value = true;
}

async function makeLink(r: EmployeeRow) {
	try {
		showLink(r.name, await createLink(r.user_id, r.has_password ? 'reset' : 'invite'));
		if (!r.has_password) load();
	} catch (err) {
		toast.show(tError(errorOf(err).code), 'error');
	}
}

async function reactivate(r: EmployeeRow) {
	try {
		await post(`/employees/${r.id}/reactivate`);
		toast.show(t('employees.detail.reactivated'));
		load();
	} catch (err) {
		toast.show(tError(errorOf(err).code), 'error');
	}
}

function menuFor(r: EmployeeRow): MenuItem[] {
	const items: MenuItem[] = [{ label: t('employees.menu.view'), icon: 'user', onClick: () => router.push(`/employees/${r.id}`) }];
	if (r.active) {
		items.push({ label: t(r.has_password ? 'employees.menu.reset' : 'employees.menu.invite'), icon: r.has_password ? 'key' : 'link', onClick: () => makeLink(r) });
		items.push({ label: t('employees.menu.offboard'), icon: 'userX', danger: true, onClick: () => ((target.value = r), (offboardOpen.value = true)) });
	} else {
		items.push({ label: t('employees.menu.reactivate'), icon: 'refresh', onClick: () => reactivate(r) });
	}
	return items;
}
</script>
