<!--
  Setup 6 · first employees. Each filled row becomes an employee with an
  invite link; the links are then shown to copy or send over WhatsApp.
-->
<template>
	<LoadError v-if="loadError" :code="loadError" @retry="load" />
	<p v-else-if="!locations" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<form v-else-if="showLinks" id="step-form" class="flex flex-col gap-4" @submit.prevent="submit">
		<Alert theme="green" :title="t('setup.invites_ready')" />
		<ul class="divide-y divide-outline-gray-1 rounded-6 border border-outline-gray-2">
			<li v-for="c in created" :key="c.link" class="flex items-center gap-2 px-3.5 py-2.5 max-md:flex-wrap">
				<span class="flex min-w-0 flex-1 flex-col max-md:basis-full">
					<span class="truncate text-base-medium text-ink-gray-8">{{ c.name }}</span>
					<span class="truncate font-mono text-sm text-ink-gray-5">{{ c.link }}</span>
				</span>
				<Button :label="t('common.copy')" @click="copy(c.link)">
					<template #prefix><Icon name="copy" /></template>
				</Button>
				<Button variant="solid" :href="waLink(message(c), c.phone)" :label="t('setup.send_whatsapp')">
					<template #prefix><Icon name="message" /></template>
				</Button>
			</li>
		</ul>
	</form>
	<template v-else-if="locations.length === 0">
		<Alert theme="amber" :title="t('setup.need_location')">
			<template #actions><Button :label="t('setup.go_location')" @click="emit('location')" /></template>
		</Alert>
		<form id="step-form" @submit.prevent="emit('empty')"></form>
	</template>
	<form v-else id="step-form" class="flex flex-col gap-4" @submit.prevent="submit">
		<Select
			v-if="locations.length > 1"
			v-model="locationId"
			size="md"
			:label="t('common.location')"
			:options="locations.map((l) => ({ label: l.name, value: l.id }))"
			:empty-text="t('common.no_results')"
		/>
		<div class="divide-y divide-outline-gray-1 overflow-hidden rounded-6 border border-outline-gray-2" role="table" :aria-label="t('setup.employees_title')">
			<div class="grid h-8 grid-cols-[170px_150px_1fr_28px] items-center gap-3 bg-surface-gray-1 pl-4 pr-2 text-sm font-medium text-ink-gray-5 max-md:hidden" role="row">
				<span role="columnheader">{{ t('setup.col_name') }}</span>
				<span role="columnheader">{{ t('setup.col_phone') }}</span>
				<span role="columnheader">{{ t('setup.col_position') }}</span>
				<span></span>
			</div>
			<div
				v-for="(r, i) in rows"
				:key="i"
				class="grid grid-cols-[1fr_1fr_28px] items-center gap-x-2 px-2 py-1.5 md:min-h-11 md:grid-cols-[170px_150px_1fr_28px] md:gap-x-3"
				role="row"
			>
				<TextInput v-model="r.name" variant="ghost" :placeholder="t('setup.ph_name')" :aria-label="t('setup.col_name')" maxlength="100" :aria-invalid="!!rowErrors[i] || undefined" />
				<TextInput v-model="r.phone" variant="ghost" :placeholder="t('setup.ph_phone')" :aria-label="t('setup.col_phone')" inputmode="tel" autocomplete="off" :aria-invalid="!!rowErrors[i] || undefined" />
				<TextInput
					v-model="r.position"
					class="max-md:col-span-2 max-md:row-start-2"
					variant="ghost"
					:placeholder="t('setup.ph_position')"
					:aria-label="t('setup.col_position')"
					maxlength="80"
					:aria-invalid="!!rowErrors[i] || undefined"
				/>
				<Button
					class="max-md:col-start-3 max-md:row-start-1"
					:class="{ invisible: rows.length === 1 }"
					variant="ghost"
					:aria-label="t('setup.remove_row')"
					:disabled="rows.length === 1"
					@click="rows = rows.filter((_, j) => j !== i)"
				>
					<template #icon><Icon name="x" :size="14" /></template>
				</Button>
				<ErrorMessage v-if="rowErrors[i]" class="col-span-full px-1.5 pb-1" :message="rowErrors[i]" />
			</div>
		</div>
		<Button class="self-start" variant="ghost" :label="t('setup.add_row')" @click="rows = [...rows, empty()]">
			<template #prefix><Icon name="userPlus" :size="14" /></template>
		</Button>
		<div class="flex items-start gap-2.5 rounded-6 bg-surface-gray-1 px-3 py-2.5 text-p-sm text-ink-gray-7">
			<Icon name="link" :size="15" class="mt-0.5 text-ink-gray-5" /><span>{{ t('setup.invite_note') }}</span>
		</div>
		<ErrorMessage v-if="error" :message="tError(error)" />
	</form>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { Alert, Button, ErrorMessage, Select, TextInput } from 'frappe-ui';
import { ApiError, get, post } from '#lib/api/client.js';
import Icon from '#lib/components/Icon.vue';
import { toast } from '#lib/components/toast.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import { filledRows, waLink, type InviteRow } from '#lib/settings/logic.js';
import type { InviteLink, Location } from '#lib/settings/types.js';
import { ensureOwnEmployee } from './own-employee.js';

const busy = defineModel<boolean>('busy', { default: false });
/** Invites created in this visit (for the finish screen). */
const sent = defineModel<number>('sent', { default: 0 });
/** True once the invite links are shown: the main button then just continues. */
const showLinks = defineModel<boolean>('showLinks', { default: false });
const emit = defineEmits<{
	done: [];
	/** Nothing filled in: same as skipping. */
	empty: [];
	/** Go to the location step (no location yet). */
	location: [];
}>();

const empty = (): InviteRow => ({ name: '', phone: '', position: '' });
const rows = ref<InviteRow[]>([empty(), empty(), empty()]);
const locations = ref<Location[] | null>(null);
const locationId = ref<number | null>(null);
const created = ref<{ name: string; phone: string; link: string }[]>([]);
const rowErrors = ref<Record<number, string>>({});
const error = ref<string | null>(null);
const loadError = ref<string | null>(null);

async function load() {
	loadError.value = null;
	try {
		locations.value = await get<Location[]>('/locations');
		locationId.value = locations.value[0]?.id ?? null;
	} catch (err) {
		loadError.value = err instanceof ApiError ? err.code : 'unknown';
	}
}
onMounted(load);

async function submit() {
	if (showLinks.value) return emit('done');
	error.value = null;
	rowErrors.value = {};
	const { rows: filled, partial } = filledRows(rows.value);
	if (partial.length) {
		rowErrors.value = Object.fromEntries(partial.map((i) => [i, t('setup.row_incomplete')]));
		return;
	}
	if (filled.length === 0) return emit('empty');
	busy.value = true;
	try {
		await ensureOwnEmployee(locationId.value);
		for (let i = 0; i < rows.value.length; i++) {
			const r = rows.value[i];
			if (!r.name.trim()) continue;
			try {
				const res = await post<{ invite: InviteLink | null }>('/employees', {
					name: r.name.trim(),
					phone: r.phone.trim(),
					position: r.position.trim(),
					location_id: locationId.value
				});
				if (res.invite) created.value.push({ name: r.name.trim(), phone: r.phone.trim(), link: location.origin + res.invite.path });
				rows.value[i] = empty();
			} catch (err) {
				rowErrors.value = { [i]: tError(err instanceof ApiError ? err.code : 'unknown') };
				return;
			}
		}
		sent.value = created.value.length;
		showLinks.value = true;
		await session.refresh();
	} catch (err) {
		error.value = err instanceof ApiError ? err.code : 'unknown';
	} finally {
		busy.value = false;
	}
}

function message(c: { name: string; link: string }) {
	return t('setup.whatsapp_message', { name: c.name, business: session.info?.business.name ?? '', link: c.link });
}
async function copy(text: string) {
	try {
		await navigator.clipboard.writeText(text);
		toast.show(t('common.copied'));
	} catch {
		toast.show(tError('unknown'), 'error');
	}
}
</script>
