<!-- Employee · read a policy and confirm its current version. -->
<template>
	<PageHeader :title="t('policies.my_title')" back="/me/policies" :bell="false" />
	<Page size="narrow" class="min-h-full">
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!item" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<article v-else class="flex flex-1 flex-col gap-3">
			<h2 class="text-2xl-semibold text-ink-gray-8">{{ item.title }}</h2>
			<p class="text-sm text-ink-gray-5">{{ t('policies.updated', { date: formatDate(isoDate(new Date(item.updated_at), session.tz)), v: item.version }) }}</p>
			<hr class="border-outline-gray-1" />
			<p class="whitespace-pre-wrap text-p-base text-ink-gray-7">{{ item.body }}</p>
			<a v-if="item.attachment_name" class="flex items-center gap-2.5 rounded border border-outline-gray-2 p-3 text-base text-ink-gray-8 hover:bg-surface-gray-1" :href="`/api/v1/policies/${item.id}/attachment`" download>
				<Icon name="file" :size="16" class="text-ink-gray-5" />
				<span class="min-w-0 flex-1 truncate">{{ item.attachment_name }}</span>
				<Icon name="download" :size="16" class="text-ink-gray-5" />
			</a>
			<span class="flex-1 md:hidden"></span>
			<p v-if="item.acked" class="flex items-center justify-center gap-1.5 text-sm md:justify-start text-ink-green-7">
				<Icon name="circleCheck" :size="15" />{{ t('policies.confirmed') }}
			</p>
			<template v-else>
				<p class="text-sm text-ink-gray-5">{{ t('policies.confirm_hint') }}</p>
				<Button variant="solid" size="lg" class="w-full md:w-auto md:self-start" :loading="busy" :label="t('policies.confirm')" @click="confirm" />
			</template>
		</article>
	</Page>
</template>

<script setup lang="ts">
import { ref, watchEffect } from 'vue';
import { useRoute } from 'vue-router';
import { Button, ErrorMessage } from 'frappe-ui';
import { ApiError, post } from '#lib/api/client.js';
import { useGet } from '#lib/api/useGet.js';
import { Icon, toast } from '#lib/components/index.js';
import { formatDate, isoDate } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import type { MyPolicy } from '#lib/policies/types.js';
import { session } from '#lib/session.js';
import { notifications } from '#lib/shell/notifications.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const route = useRoute();
// `mine=1`: an admin who is also an employee sees their own confirmation.
const { data: item, error } = useGet<MyPolicy>(() => `/policies/${route.params.id}?mine=1`);
const busy = ref(false);

watchEffect(() => {
	const link = `/me/policies/${route.params.id}`;
	const ids = notifications.rows.filter((n) => !n.read_at && n.link === link).map((n) => n.id);
	if (ids.length) notifications.read(ids);
});

async function confirm() {
	busy.value = true;
	try {
		await post(`/policies/${route.params.id}/ack`, {});
		if (item.value) item.value.acked = true;
		toast.show(t('policies.confirmed_toast'));
	} catch (e) {
		toast.show(tError(e instanceof ApiError ? e.code : null), 'error');
	} finally {
		busy.value = false;
	}
}
</script>
