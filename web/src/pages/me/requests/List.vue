<!-- Employee: my requests with the leave balance (09.14, empty 09.15, choose type 09.16). -->
<template>
	<PageHeader :title="t('nav.requests')">
		<Button v-if="!viewport.phone" variant="solid" @click="picking = true">
			<template #prefix><Icon name="plus" /></template>
			{{ t('requests.my.request') }}
		</Button>
	</PageHeader>
	<Page size="narrow" class="min-h-full">
		<div v-if="balance" class="flex flex-col gap-2 border-b border-outline-gray-1 pb-4">
			<div class="flex items-baseline gap-1.5">
				<span class="text-base text-ink-gray-6">{{ t('requests.my.balance_label') }}</span>
				<span class="ml-1 text-lg-semibold text-ink-gray-9">{{ left }}</span>
				<span class="text-p-sm text-ink-gray-5">{{ t('requests.my.of_days', { n: balance.quota }) }}</span>
				<span class="flex-1" />
				<span class="text-sm text-ink-gray-5">{{ t('requests.my.resets') }}</span>
			</div>
			<Progress size="sm" :value="balance.quota ? Math.max(0, Math.min(100, ((left ?? 0) / balance.quota) * 100)) : 0" :aria-label="t('requests.my.balance_label')" />
		</div>

		<template v-if="error">
			<ErrorMessage :message="tError(error)" />
			<div><Button variant="subtle" @click="load">{{ t('common.retry') }}</Button></div>
		</template>
		<p v-else-if="!rows" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<!-- With no rows the empty state takes the free space, centred (Figma 09.15). -->
		<div v-else-if="rows.length === 0" class="flex flex-1 flex-col justify-center">
			<Empty icon="inbox" :title="t('requests.my.empty_title')" :text="t('requests.my.empty_text')" />
		</div>
		<ul v-else class="-mt-2 divide-y divide-outline-gray-1">
			<li v-for="r in rows" :key="r.id">
				<RouterLink :to="`/me/requests/${r.id}`" class="-mx-2 flex min-h-[58px] items-center gap-2.5 rounded px-2 py-2.5 hover:bg-surface-gray-1">
					<span class="grid size-[30px] flex-none place-items-center rounded bg-surface-gray-2 text-ink-gray-7"><Icon :name="kindIcon(r)" :size="15" /></span>
					<span class="flex min-w-0 flex-1 flex-col gap-0.5">
						<span class="truncate text-base text-ink-gray-8">{{ requestTitle(r) }}</span>
						<span class="truncate text-sm text-ink-gray-5">{{ myRequestMeta(r, session.tz) }}</span>
					</span>
					<StatusBadge :tone="requestTone(r.status)" :label="t(`status.${r.status}`)" />
				</RouterLink>
			</li>
		</ul>

		<template v-if="viewport.phone">
			<span v-if="rows?.length !== 0" class="flex-1" />
			<Button variant="solid" size="lg" class="w-full" @click="picking = true">{{ t('requests.my.request') }}</Button>
		</template>
	</Page>

	<Sheet v-model:open="picking" :title="t('requests.pick.title')">
		<TypePicker :left="left" />
	</Sheet>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { RouterLink } from 'vue-router';
import { Button, ErrorMessage, Progress } from 'frappe-ui';
import { get, ApiError } from '#lib/api/client.js';
import { Empty, Icon, StatusBadge, requestTone } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import Sheet from '#lib/requests/Sheet.vue';
import TypePicker from '#lib/requests/TypePicker.vue';
import { formBalance, kindIcon, myRequestMeta, requestTitle } from '#lib/requests/logic.js';
import type { Balance, RequestRow } from '#lib/requests/types.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';

const rows = ref<RequestRow[] | null>(null);
const balance = ref<Balance | null>(null);
const error = ref<string | null>(null);
const picking = ref(false);

async function load() {
	error.value = null;
	try {
		const [r, b] = await Promise.all([get<RequestRow[]>('/me/requests'), get<{ year: number; balance: Balance }>('/me/leave-balance')]);
		rows.value = r;
		balance.value = b.balance;
	} catch (e) {
		error.value = e instanceof ApiError ? e.code : 'unknown';
	}
}
load();

const left = computed(() => (balance.value ? formBalance(balance.value, 0).before : null));
</script>
