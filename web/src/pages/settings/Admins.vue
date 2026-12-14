<!-- 08.7 Admins: list, make an employee Admin, revoke (the owner can't be revoked). -->
<template>
	<SettingsTitle :title="t('settings.nav.admins')" :subtitle="t('settings.admins.subtitle')">
		<Button variant="solid" :label="t('settings.admins.make')" @click="openPick"><template #prefix><Icon name="shield" /></template></Button>
	</SettingsTitle>

	<LoadError v-if="loadError" :code="loadError" @retry="reload" />
	<p v-else-if="!rows" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<template v-else>
		<div class="max-w-3xl rounded-lg border border-outline-gray-2 bg-surface-base">
			<List class="list-row-px-4" :columns="{ base: ['minmax(0,1fr)', 'auto'], md: ['minmax(0,1fr)', '150px', '130px', '136px'] }">
				<ListHeader class="max-md:!hidden">
					<ListHeaderCell>{{ t('settings.admins.col_name') }}</ListHeaderCell>
					<ListHeaderCell>{{ t('settings.admins.col_role') }}</ListHeaderCell>
					<ListHeaderCell>{{ t('settings.admins.col_since') }}</ListHeaderCell>
					<ListHeaderCell><span class="sr-only">{{ t('settings.admins.col_actions') }}</span></ListHeaderCell>
				</ListHeader>
				<ListRows :items="admins" v-slot="{ item: r }">
					<ListRow class="min-h-[60px]">
						<ListCell>
							<span class="flex min-w-0 items-center gap-2.5">
								<Avatar :name="r.name" size="sm" />
								<span class="flex min-w-0 flex-col gap-0.5">
									<span class="truncate text-base text-ink-gray-8">{{ r.name }}</span>
									<span v-if="sub(r)" class="truncate text-sm text-ink-gray-5">{{ sub(r) }}</span>
									<span v-if="r.admin_since" class="text-sm text-ink-gray-5 md:hidden">{{ t('settings.admins.col_since') }}: {{ since(r) }}</span>
								</span>
							</span>
						</ListCell>
						<ListCell :class="r.is_owner ? '' : 'max-md:hidden'"><StatusBadge :label="r.is_owner ? t('settings.admins.role_owner') : t('settings.admins.role_admin')" /></ListCell>
						<ListCell class="text-base text-ink-gray-7 max-md:hidden">{{ since(r) }}</ListCell>
						<ListCell :class="['justify-end', r.is_owner && 'max-md:hidden']">
							<span v-if="r.is_owner" class="text-ink-gray-4" :aria-label="t('settings.admins.owner_locked')">–</span>
							<Button v-else variant="subtle" theme="red" :label="t('settings.admins.revoke')" @click="openRevoke(r)"><template #prefix><Icon name="userX" /></template></Button>
						</ListCell>
					</ListRow>
				</ListRows>
			</List>
		</div>
		<Note class="max-w-3xl">{{ t('settings.admins.note') }}</Note>
	</template>

	<Modal v-model:open="pickOpen" :title="t('settings.admins.make')" size="md">
		<p v-if="!candidates.length" class="text-p-sm text-ink-gray-5">{{ t('settings.admins.pick_empty') }}</p>
		<form v-else id="grant-form" class="flex flex-col gap-4" @submit.prevent="grant">
			<Select v-model="picked" class="w-full" :label="t('settings.admins.pick_label')" :description="t('settings.admins.pick_help')" :placeholder="t('settings.admins.pick_placeholder')" :options="candidateOptions" :empty-text="t('common.no_results')" />
			<ErrorMessage v-if="error" role="alert" :message="tError(error)" />
		</form>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" type="submit" form="grant-form" :disabled="busy || picked === null" :label="t('settings.admins.make')"><template #prefix><Icon name="shield" /></template></Button>
			</div>
		</template>
	</Modal>

	<Modal v-model:open="revokeOpen" :title="t('settings.admins.revoke_title', { name: revoking?.name ?? '' })" size="md">
		<div class="flex flex-col gap-3">
			<p class="text-p-base text-ink-gray-7">{{ t('settings.admins.revoke_text', { name: revoking?.name ?? '' }) }}</p>
			<ErrorMessage v-if="error" role="alert" :message="tError(error)" />
		</div>
		<template #actions="{ close }">
			<div class="flex justify-end gap-2">
				<Button :label="t('common.cancel')" @click="close" />
				<Button variant="solid" theme="red" :disabled="busy" :label="t('settings.admins.revoke')" @click="revoke"><template #prefix><Icon name="userX" /></template></Button>
			</div>
		</template>
	</Modal>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { useRouter } from 'vue-router';
import { Button, ErrorMessage, Select } from 'frappe-ui';
import { List, ListCell, ListHeader, ListHeaderCell, ListRow, ListRows } from 'frappe-ui/list';
import { ApiError, del, post } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Avatar, Icon, Modal, StatusBadge, toast } from '#lib/components/index.js';
import { formatDate, isoDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import Note from '#lib/settings/Note.vue';
import SettingsTitle from '#lib/settings/SettingsTitle.vue';
import type { AdminRow } from '#lib/settings/types.js';

const router = useRouter();
const { data: rows, error: loadError, reload } = useGet<AdminRow[]>('/settings/admins');
const pickOpen = ref(false);
const picked = ref<string | number | null>(null);
const revoking = ref<AdminRow | null>(null);
const revokeOpen = ref(false);
const busy = ref(false);
const error = ref<string | null>(null);

const admins = computed(() => (rows.value ?? []).filter((r) => r.is_admin));
const candidates = computed(() => (rows.value ?? []).filter((r) => !r.is_admin));
const candidateOptions = computed(() => candidates.value.map((c) => ({ label: c.position ? `${c.name} · ${c.position}` : c.name, value: c.id })));

function sub(r: AdminRow): string {
	if (r.is_owner) return r.employee_id ? t('settings.admins.owner_employee') : t('settings.admins.owner');
	return r.position ?? r.phone ?? r.email ?? '';
}
const since = (r: AdminRow) => (r.admin_since ? formatDate(isoDate(new Date(r.admin_since), session.tz)) : '–');

function openPick() {
	error.value = null;
	pickOpen.value = true;
}
function openRevoke(r: AdminRow) {
	revoking.value = r;
	error.value = null;
	revokeOpen.value = true;
}

async function grant() {
	const user = candidates.value.find((c) => c.id === picked.value);
	if (!user) return;
	busy.value = true;
	error.value = null;
	try {
		await post(`/settings/admins/${user.id}`);
		pickOpen.value = false;
		picked.value = null;
		toast.show(t('settings.admins.granted', { name: user.name }));
		await reload();
	} catch (err) {
		error.value = err instanceof ApiError ? err.code : 'unknown';
	} finally {
		busy.value = false;
	}
}

async function revoke() {
	const r = revoking.value;
	if (!r) return;
	busy.value = true;
	error.value = null;
	try {
		await del(`/settings/admins/${r.id}`);
		revokeOpen.value = false;
		toast.show(t('settings.admins.revoked', { name: r.name }));
		if (r.id === session.user?.id) {
			await session.refresh();
			router.push('/me');
			return;
		}
		await reload();
	} catch (err) {
		error.value = err instanceof ApiError ? err.code : 'unknown';
	} finally {
		busy.value = false;
	}
}
</script>
