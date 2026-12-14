<!--
  Employee profile (03.5–03.11): band with actions, tabs (personal info, documents
  & contract, warnings, assets) and a side column with leave, account and attendance.
-->
<template>
	<PageHeader :title="emp?.name ?? t('employees.title')" back="/employees" :crumb="t('employees.title')" />
	<input ref="photoInput" class="sr-only" type="file" accept="image/jpeg,image/png,image/webp" tabindex="-1" :aria-label="t('employees.detail.photo_change')" @change="uploadPhoto" />

	<Empty v-if="loadError" icon="userX" :title="loadError === 'common.not_found' ? t('employees.detail.not_found') : tError(loadError)">
		<Button route="/employees" :label="t('common.back')" />
	</Empty>
	<p v-else-if="!emp" class="p-6 text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<div v-else class="flex flex-col gap-4 p-4 md:p-6">
		<!-- Band: photo, name, badges, actions. -->
		<div class="flex flex-wrap items-center gap-3.5">
			<button type="button" class="relative rounded-full" :aria-label="t('employees.detail.photo_change')" @click="photoInput?.click()">
				<Avatar :name="emp.name" :src="photo" size="3xl" />
				<span class="absolute -bottom-0.5 -right-0.5 grid size-5 place-items-center rounded-full border border-outline-gray-2 bg-surface-base text-ink-gray-5"><Icon name="camera" :size="12" /></span>
			</button>
			<div class="flex min-w-0 flex-1 flex-col gap-1">
				<p class="truncate text-xl-semibold text-ink-gray-8">{{ emp.name }}</p>
				<div class="flex flex-wrap items-center gap-x-2.5 gap-y-1">
					<span class="text-base text-ink-gray-5">{{ emp.position }} · {{ emp.location_name }}</span>
					<StatusBadge :tone="typeTone(emp.employment_type)" :label="typeLabel(emp.employment_type)" />
					<StatusBadge v-if="activeWarning" tone="amber" :label="t('employees.warnings.active_badge', { n: activeWarning.level })" />
					<StatusBadge v-else v-bind="acct" />
				</div>
			</div>
			<div class="flex items-center gap-2 max-md:w-full">
				<Button variant="outline" :class="viewport.phone ? 'flex-1' : ''" @click="editOpen = true">
					<template #prefix><Icon name="edit" :size="14" /></template>
					{{ t('employees.detail.edit') }}
				</Button>
				<Menu boxed :label="t('employees.detail.more')" :items="menu" />
			</div>
		</div>

		<Alert v-if="emp.active && emp.exit_date" theme="amber" :icon="icons.userX" :title="t('employees.offboard.banner', { date: formatDate(emp.exit_date), reason: emp.exit_reason ? t(`employees.exit_reason.${emp.exit_reason}`) : '' })">
			<template #actions><Button :label="t('employees.menu.cancel_offboard')" @click="cancelOffboard" /></template>
		</Alert>
		<Alert
			v-if="!emp.active"
			theme="gray"
			:icon="icons.userX"
			:title="t('employees.detail.inactive_note', { date: formatDate(emp.deactivated_at) })"
			:description="emp.deactivation_reason ? t('employees.detail.inactive_reason', { reason: emp.deactivation_reason }) : undefined"
		>
			<template #actions><Button :label="t('employees.menu.reactivate')" @click="reactivate" /></template>
		</Alert>

		<div class="-mx-4 overflow-x-auto px-4 md:mx-0 md:px-0">
			<TabButtons class="w-max" :model-value="tab" :options="tabs" :aria-label="t('employees.title')">
				<template #suffix="{ button }">
					<span v-if="button.value === 'docs'" class="text-ink-gray-5">{{ docs.length }}</span>
					<span v-else-if="button.value === 'warnings'" class="text-ink-gray-5">{{ warnings.length }}</span>
				</template>
			</TabButtons>
		</div>

		<div class="grid gap-4 lg:grid-cols-[minmax(0,1fr)_340px]">
			<div class="flex min-w-0 flex-col gap-4">
				<AssetsCard v-if="tab === 'assets'" :employee-id="emp.id" />

				<template v-else-if="tab === 'docs'">
					<Alert
						v-if="emp.active && contract && (contract.ended || contract.days <= 60)"
						theme="amber"
						:description="contract.ended ? t('employees.docs.contract_ended_notice', { date: formatDate(contractEnd) }) : t('employees.docs.contract_notice', { date: formatDate(contractEnd), n: contract.days })"
					/>
					<ProfileCard icon="folder" :title="t('employees.docs.title')" :count="docs.length" flush>
						<template #right>
							<Button variant="solid" @click="uploadOpen = true">
								<template #prefix><Icon name="upload" :size="14" /></template>
								{{ t('employees.docs.upload') }}
							</Button>
						</template>
						<Empty v-if="!docs.length" icon="folder" :title="t('employees.docs.empty')" :text="t('employees.docs.empty_text')" />
						<List v-else class="list-row-px-4" :columns="{ base: ['minmax(0,1fr)', '64px'], md: ['minmax(0,1fr)', '115px', '175px', '100px', '64px'] }">
							<ListHeader v-if="!viewport.phone">
								<ListHeaderCell>{{ t('employees.docs.col_doc') }}</ListHeaderCell>
								<ListHeaderCell>{{ t('employees.docs.col_type') }}</ListHeaderCell>
								<ListHeaderCell>{{ t('employees.docs.col_valid') }}</ListHeaderCell>
								<ListHeaderCell>{{ t('employees.docs.col_uploaded') }}</ListHeaderCell>
								<ListHeaderCell><span class="sr-only">{{ t('employees.detail.more') }}</span></ListHeaderCell>
							</ListHeader>
							<ListRow v-for="d in docs" :key="d.id" class="min-h-14 py-2">
								<ListCell class="items-start gap-2">
									<Icon :name="d.mime.startsWith('image/') ? 'image' : 'file'" :size="14" class="mt-0.5 text-ink-gray-5" />
									<span class="flex min-w-0 flex-col gap-0.5">
										<a class="truncate text-base text-ink-gray-8 hover:underline" :href="`/api/v1/documents/${d.id}/file`" download>{{ d.title || d.file_name }}</a>
										<span v-if="d.note" class="truncate text-sm text-ink-gray-5">{{ d.note }}</span>
										<span class="truncate text-sm text-ink-gray-5 md:hidden">{{ [docTypeLabel(d.doc_type), d.contract_start || d.contract_end ? validity(d) : ''].filter(Boolean).join(' · ') }}</span>
									</span>
								</ListCell>
								<ListCell class="truncate text-base text-ink-gray-7 max-md:hidden">{{ docTypeLabel(d.doc_type) }}</ListCell>
								<ListCell class="flex-col !items-start justify-center max-md:hidden">
									<template v-if="d.contract_start || d.contract_end">
										<span class="truncate text-base text-ink-gray-7">{{ validity(d) }}</span>
										<span v-if="d.doc_type === 'contract' && d.contract_end === contractEnd && contract && emp.active" class="text-sm text-ink-gray-5">
											{{ contract.ended ? t('employees.docs.ended') : t('employees.docs.ends_in', { n: contract.days }) }}
										</span>
									</template>
									<span v-else class="text-ink-gray-4">–</span>
								</ListCell>
								<ListCell class="text-base text-ink-gray-5 max-md:hidden">{{ formatDate(tsDate(d.created_at)) }}</ListCell>
								<ListCell class="justify-end gap-0.5">
									<Button variant="ghost" :href="`/api/v1/documents/${d.id}/file`" download target="_self" :aria-label="t('employees.docs.download', { name: d.file_name })">
										<template #icon><Icon name="download" /></template>
									</Button>
									<Menu :label="t('employees.docs.menu', { name: d.file_name })" :items="[{ label: t('common.delete'), icon: 'trash', danger: true, onClick: () => ((deleting = d), (deleteOpen = true)) }]" />
								</ListCell>
							</ListRow>
						</List>
					</ProfileCard>
				</template>

				<template v-else-if="tab === 'warnings'">
					<div class="flex items-center gap-2">
						<h2 class="flex-1 text-lg-semibold text-ink-gray-8">{{ t('employees.warnings.history') }}</h2>
						<Button variant="solid" @click="warnOpen = true">
							<template #prefix><Icon name="flag" :size="14" /></template>
							{{ t('employees.warnings.issue') }}
						</Button>
					</div>
					<div v-if="!warnings.length" class="rounded-lg border border-outline-gray-2"><Empty icon="flag" :title="t('employees.warnings.empty')" :text="t('employees.warnings.empty_text')" /></div>
					<WarningCard v-for="w in warnings" :key="w.id" :w="w" />
					<Alert theme="gray" :description="t('employees.warnings.note', { name: first })" />
				</template>

				<template v-else>
					<ProfileCard icon="building" :title="t('employees.detail.work')">
						<dl class="grid grid-cols-[110px_minmax(0,1fr)] gap-x-4 gap-y-2.5 text-base md:grid-cols-[150px_minmax(0,1fr)]">
							<template v-for="[k, v] in workRows" :key="k">
								<dt class="text-ink-gray-5">{{ k }}</dt>
								<dd class="break-words text-ink-gray-8">{{ v }}</dd>
							</template>
						</dl>
					</ProfileCard>
					<ProfileCard icon="user" :title="t('employees.detail.personal')">
						<dl class="grid grid-cols-[110px_minmax(0,1fr)] gap-x-4 gap-y-2.5 text-base md:grid-cols-[150px_minmax(0,1fr)]">
							<template v-for="[k, v] in personalRows" :key="k">
								<dt class="text-ink-gray-5">{{ k }}</dt>
								<dd class="break-words text-ink-gray-8">{{ v }}</dd>
							</template>
						</dl>
					</ProfileCard>
				</template>
			</div>

			<aside class="flex min-w-0 flex-col gap-4">
				<ProfileCard icon="sun" :title="t('employees.detail.leave_title', { year: balance?.year ?? now.slice(0, 4) })">
					<template #right>
						<Button variant="ghost" @click="openLeave">
							{{ t('employees.detail.leave_edit') }}
							<template #suffix><Icon name="chevronRight" :size="14" /></template>
						</Button>
					</template>
					<template v-if="balance">
						<div class="flex items-baseline gap-1.5">
							<span class="text-3xl font-semibold text-ink-gray-8">{{ balance.balance.remaining }}</span>
							<span class="text-p-sm text-ink-gray-5">{{ t('employees.detail.leave_of', { n: balance.balance.quota }) }}</span>
						</div>
						<Progress :value="leavePct" size="md" />
						<span class="text-sm text-ink-gray-5">{{ t('employees.detail.leave_caption', { used: balance.balance.used, date: formatDate(`${balance.year + 1}-01-01`) }) }}</span>
						<span v-if="balance.balance.pending > 0" class="text-sm text-ink-gray-5">{{ t('employees.detail.leave_pending', { n: balance.balance.pending }) }}</span>
					</template>
					<span v-else class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</span>
				</ProfileCard>

				<ProfileCard icon="smartphone" :title="t('employees.detail.account')">
					<dl class="grid grid-cols-[110px_minmax(0,1fr)] items-center gap-x-4 gap-y-2.5 text-base">
						<dt class="text-ink-gray-5">{{ t('employees.detail.account_status') }}</dt>
						<dd><StatusBadge v-bind="acct" /></dd>
						<dt class="text-ink-gray-5">{{ t('employees.detail.signs_in_with') }}</dt>
						<dd class="break-words text-ink-gray-8">{{ formatPhone(emp.phone) || emp.email || '–' }}</dd>
						<dt class="text-ink-gray-5">{{ t('employees.detail.last_clock_in') }}</dt>
						<dd class="text-ink-gray-8">{{ lastIn ? formatMoment(lastIn) : '–' }}</dd>
					</dl>
					<Button v-if="emp.active" variant="outline" class="mt-2 w-full" @click="showLink">
						<template #prefix><Icon :name="emp.has_password ? 'key' : 'link'" :size="14" /></template>
						{{ t(emp.has_password ? 'employees.detail.reset_password' : 'employees.detail.new_invite') }}
					</Button>
				</ProfileCard>

				<ProfileCard icon="clock" :title="t('employees.detail.attendance_title', { month: month ? monthName(month.month) : '' })">
					<div class="grid grid-cols-4 gap-2">
						<div v-for="s in stats" :key="s.label" class="flex flex-col gap-0.5">
							<span class="whitespace-nowrap text-lg-semibold text-ink-gray-8">{{ s.value }}</span>
							<span class="text-sm text-ink-gray-5">{{ s.label }}</span>
						</div>
					</div>
				</ProfileCard>
			</aside>
		</div>

		<EditEmployeePanel v-model:open="editOpen" :employee="emp" :locations="locations ?? []" @saved="loadEmployee" />
		<OffboardDialog v-model:open="offboardOpen" :employee="emp" @done="loadEmployee" />
		<UploadDocumentDialog v-model:open="uploadOpen" :employee="emp" @uploaded="loadDocs" />
		<IssueWarningDialog v-model:open="warnOpen" :employee="emp" :level="nextWarningLevel(warnings)" @issued="loadWarnings" />
		<LinkDialog v-model:open="linkOpen" :link="link" :name="emp.name" />

		<Modal v-model:open="leaveOpen" size="sm" :title="t('employees.detail.leave_dialog', { name: emp.name })">
			<form id="leave-form" class="flex flex-col gap-2" @submit.prevent="saveLeave(leaveQuota)">
				<TextInput
					v-model="leaveQuota"
					type="number"
					min="0"
					max="365"
					required
					:label="t('employees.form.leave_quota')"
					:description="emp.leave_quota === null ? t('employees.form.leave_quota_help', { n: emp.leave_quota_effective }) : undefined"
					:error="leaveError ? tError(leaveError) : undefined"
				/>
				<Button v-if="emp.leave_quota !== null" variant="ghost" class="self-start" :label="t('employees.form.leave_quota_default')" @click="saveLeave(null)" />
			</form>
			<template #actions="{ close }">
				<div class="flex justify-end gap-2">
					<Button :label="t('common.cancel')" @click="close" />
					<Button variant="solid" type="submit" form="leave-form" :label="t('common.save')" />
				</div>
			</template>
		</Modal>

		<Modal v-model:open="deleteOpen" size="sm" :title="t('employees.docs.delete_title')" :description="t('employees.docs.delete_text', { name: deleting?.file_name ?? '' })">
			<template #actions="{ close }">
				<div class="flex justify-end gap-2">
					<Button :label="t('common.cancel')" @click="close" />
					<Button variant="solid" theme="red" @click="deleteDoc">
						<template #prefix><Icon name="trash" :size="14" /></template>
						{{ t('common.delete') }}
					</Button>
				</div>
			</template>
		</Modal>
	</div>
</template>

<script setup lang="ts">
import { computed, ref, useTemplateRef, watch } from 'vue';
import { useRoute } from 'vue-router';
import { Alert, Button, Progress, TabButtons, TextInput } from 'frappe-ui';
import { List, ListCell, ListHeader, ListHeaderCell, ListRow } from 'frappe-ui/list';
import { del, get, patch, post, qs, upload } from '#lib/api/client.js';
import { Avatar, Empty, Icon, icons, Modal, StatusBadge, toast } from '#lib/components/index.js';
import AssetsCard from '#lib/employees/AssetsCard.vue';
import EditEmployeePanel from '#lib/employees/EditEmployeePanel.vue';
import IssueWarningDialog from '#lib/employees/IssueWarningDialog.vue';
import { accountBadge, createLink, docTypeLabel, errorOf, formatMoment, monthName, today, tsDate, typeLabel, typeTone } from '#lib/employees/labels.js';
import LinkDialog from '#lib/employees/LinkDialog.vue';
import { contractState, firstName, formatPhone, latestContractEnd, maskAccount, nextWarningLevel, overtimeMinutes } from '#lib/employees/logic.js';
import Menu, { type MenuItem } from '#lib/employees/Menu.vue';
import OffboardDialog from '#lib/employees/OffboardDialog.vue';
import ProfileCard from '#lib/employees/ProfileCard.vue';
import type { Balance, DocumentRow, EmployeeDetail, LinkCreated, Location, MonthView, OvertimeRow, WarningRow } from '#lib/employees/types.js';
import UploadDocumentDialog from '#lib/employees/UploadDocumentDialog.vue';
import WarningCard from '#lib/employees/WarningCard.vue';
import { formatDate, formatDuration, formatRange } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';
import { useGet } from '#lib/api/useGet.js';

const route = useRoute();
const id = computed(() => Number(route.params.id));
const tab = computed(() => String(route.query.tab ?? 'data'));
const photoInput = useTemplateRef<HTMLInputElement>('photoInput');

const emp = ref<EmployeeDetail | null>(null);
const docs = ref<DocumentRow[]>([]);
const warnings = ref<WarningRow[]>([]);
const balance = ref<{ year: number; balance: Balance } | null>(null);
const month = ref<MonthView | null>(null);
const overtime = ref<OvertimeRow[]>([]);
const { data: locations } = useGet<Location[]>('/locations');
const loadError = ref<string | null>(null);
const photoVersion = ref(0);

const editOpen = ref(false);
const leaveOpen = ref(false);
const leaveQuota = ref<number | string>(12);
const leaveError = ref<string | null>(null);
const linkOpen = ref(false);
const link = ref<LinkCreated | null>(null);
const offboardOpen = ref(false);
const uploadOpen = ref(false);
const warnOpen = ref(false);
const deleting = ref<DocumentRow | null>(null);
const deleteOpen = ref(false);

async function loadEmployee() {
	try {
		emp.value = await get<EmployeeDetail>(`/employees/${id.value}`);
		loadError.value = null;
	} catch (err) {
		loadError.value = errorOf(err).code;
	}
}
const loadDocs = async () => (docs.value = await get<DocumentRow[]>(`/employees/${id.value}/documents`).catch(() => docs.value));
const loadWarnings = async () => (warnings.value = await get<WarningRow[]>(`/employees/${id.value}/warnings`).catch(() => warnings.value));
const loadBalance = async () => (balance.value = await get<{ year: number; balance: Balance }>(`/employees/${id.value}/leave-balance`).catch(() => null));

watch(
	id,
	(eid) => {
		emp.value = null;
		docs.value = [];
		warnings.value = [];
		balance.value = null;
		month.value = null;
		loadEmployee();
		loadDocs();
		loadWarnings();
		loadBalance();
		get<MonthView>(`/attendance/employee/${eid}`)
			.then((m) => (month.value = m))
			.catch(() => {});
		get<{ rows: OvertimeRow[] }>(`/requests${qs({ employee_id: eid, kind: 'overtime', status: 'approved', limit: 500 })}`)
			.then((r) => (overtime.value = r.rows))
			.catch(() => (overtime.value = []));
	},
	{ immediate: true }
);

const now = today();
const photo = computed(() => (emp.value?.has_photo ? `/api/v1/employees/${id.value}/photo?v=${photoVersion.value}` : null));
const acct = computed(() => accountBadge(emp.value!));
const contractEnd = computed(() => latestContractEnd(docs.value));
const contract = computed(() => contractState(contractEnd.value, now));
const activeWarning = computed(() => warnings.value.filter((w) => w.active).sort((a, b) => b.level - a.level)[0]);
const lastIn = computed(() => month.value?.days.find((d) => d.record?.in_at)?.record?.in_at ?? null);
const otMinutes = computed(() => (month.value ? overtimeMinutes(overtime.value, `${month.value.year}-${String(month.value.month).padStart(2, '0')}`) : 0));
const first = computed(() => firstName(emp.value?.name ?? ''));
const leavePct = computed(() => {
	const b = balance.value?.balance;
	return b && b.quota > 0 ? Math.max(0, Math.min(100, (b.remaining / b.quota) * 100)) : 0;
});

const tabHref = (key: string) => (key === 'data' ? `/employees/${id.value}` : `/employees/${id.value}?tab=${key}`);
const tabs = computed(() =>
	(
		[
			['data', 'employees.detail.tab_data', 'user'],
			['docs', 'employees.detail.tab_docs', 'folder'],
			['warnings', 'employees.detail.tab_warnings', 'flag'],
			['assets', 'employees.detail.tab_assets', 'layers']
		] as const
	).map(([value, label, icon]) => ({ value, label: t(label), iconLeft: icons[icon], route: tabHref(value) }))
);

const workRows = computed((): [string, string][] => {
	const e = emp.value!;
	const rows: [string, string][] = [
		[t('employees.detail.employee_no'), e.employee_no || '–'],
		[t('employees.detail.position'), e.position],
		[t('employees.detail.location'), e.location_name],
		[t('employees.detail.join_date'), formatDate(e.join_date, { long: true })]
	];
	if (e.probation_end) rows.push([t('employees.detail.probation_end'), formatDate(e.probation_end, { long: true })]);
	rows.push([
		t('employees.detail.type'),
		contractEnd.value ? t('employees.detail.type_until', { type: typeLabel(e.employment_type), date: formatDate(contractEnd.value, { long: true }) }) : typeLabel(e.employment_type)
	]);
	return rows;
});

const personalRows = computed((): [string, string][] => {
	const e = emp.value!;
	const bank = [[e.bank_name, maskAccount(e.bank_account)].filter(Boolean).join(' '), e.bank_holder ? t('employees.detail.bank_holder', { name: e.bank_holder }) : ''].filter(Boolean).join(' · ');
	return [
		[t('employees.detail.phone'), formatPhone(e.phone) || '–'],
		...(e.email ? [[t('employees.detail.email'), e.email] as [string, string]] : []),
		[t('employees.detail.birth_date'), formatDate(e.birth_date, { long: true }) || '–'],
		[t('employees.detail.address'), e.address || '–'],
		[t('employees.detail.emergency'), [e.emergency_name, e.emergency_phone].filter(Boolean).join(' · ') || '–'],
		[t('employees.detail.bank'), bank || '–']
	];
});

const stats = computed(() => {
	const m = month.value;
	const ot = otMinutes.value;
	return [
		{ label: t('employees.detail.present'), value: m ? m.counts.present + m.counts.late : '–' },
		{ label: t('employees.detail.late'), value: m?.counts.late ?? '–' },
		{ label: t('employees.detail.unexcused'), value: m?.counts.alfa ?? '–' },
		{ label: t('employees.detail.overtime'), value: ot === 0 ? '0' : ot % 60 === 0 ? t('employees.detail.overtime_value', { h: ot / 60 }) : formatDuration(ot) }
	];
});

const menu = computed((): MenuItem[] => {
	const e = emp.value;
	if (!e) return [];
	const items: MenuItem[] = [{ label: t('employees.menu.photo'), icon: 'camera', onClick: () => photoInput.value?.click() }];
	if (e.active) {
		items.push({ label: t(e.has_password ? 'employees.menu.reset' : 'employees.menu.invite'), icon: e.has_password ? 'key' : 'link', onClick: showLink });
		if (e.exit_date) items.push({ label: t('employees.menu.cancel_offboard'), icon: 'x', onClick: cancelOffboard });
		else items.push({ label: t('employees.menu.offboard'), icon: 'userX', danger: true, onClick: () => (offboardOpen.value = true) });
	} else {
		items.push({ label: t('employees.menu.reactivate'), icon: 'refresh', onClick: reactivate });
	}
	return items;
});

function validity(d: DocumentRow): string {
	if (d.contract_start && d.contract_end) return formatRange(d.contract_start, d.contract_end);
	if (d.contract_end) return t('employees.contract_until', { date: formatDate(d.contract_end) });
	return formatDate(d.contract_start);
}

/** Runs an action; a failure becomes an error toast. */
async function attempt(fn: () => Promise<unknown>) {
	try {
		await fn();
	} catch (err) {
		toast.show(tError(errorOf(err).code), 'error');
	}
}

const showLink = () =>
	attempt(async () => {
		if (!emp.value) return;
		link.value = await createLink(emp.value.user_id, emp.value.has_password ? 'reset' : 'invite');
		linkOpen.value = true;
	});

const reactivate = () =>
	attempt(async () => {
		await post(`/employees/${id.value}/reactivate`);
		toast.show(t('employees.detail.reactivated'));
		loadEmployee();
	});

const cancelOffboard = () =>
	attempt(async () => {
		await post(`/employees/${id.value}/offboard/cancel`, {});
		toast.show(t('employees.offboard.cancelled'));
		loadEmployee();
	});

const deleteDoc = () =>
	attempt(async () => {
		if (!deleting.value) return;
		await del(`/documents/${deleting.value.id}`);
		toast.show(t('employees.docs.deleted'));
		deleteOpen.value = false;
		loadDocs();
	});

async function uploadPhoto(e: Event) {
	const el = e.currentTarget as HTMLInputElement;
	const file = el.files?.[0];
	el.value = '';
	if (!file) return;
	await attempt(async () => {
		await upload(`/employees/${id.value}/photo`, { file });
		await loadEmployee();
		photoVersion.value++;
		toast.show(t('employees.detail.photo_saved'));
	});
}

function openLeave() {
	leaveQuota.value = emp.value?.leave_quota_effective ?? 12;
	leaveError.value = null;
	leaveOpen.value = true;
}

/** `null` drops the override so the business default applies again. */
async function saveLeave(quota: number | string | null) {
	leaveError.value = null;
	try {
		await patch(`/employees/${id.value}`, { leave_quota: quota === null ? null : Number(quota) });
		leaveOpen.value = false;
		toast.show(t('employees.detail.saved'));
		loadEmployee();
		loadBalance();
	} catch (err) {
		leaveError.value = errorOf(err).code;
	}
}
</script>
