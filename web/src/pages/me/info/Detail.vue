<!-- Employee · announcement detail. Opening it marks it read (and its notification). -->
<template>
	<PageHeader :title="t('announcements.title')" back="/me/info" :bell="false" />
	<Page size="narrow">
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!item" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<article v-else class="flex flex-col gap-3">
			<h2 class="text-2xl-semibold text-ink-gray-8">{{ item.title }}</h2>
			<p class="flex items-center gap-2 text-sm text-ink-gray-5">
				<Avatar :name="item.author_name ?? '?'" size="sm" />
				<span>{{ item.author_name ?? '–' }} · {{ detailWhen(item.created_at, session.tz) }}</span>
			</p>
			<hr class="border-outline-gray-1" />
			<p class="whitespace-pre-line text-p-base text-ink-gray-7">{{ item.body }}</p>
			<a v-if="item.attachment_name" class="flex items-center gap-2.5 rounded border border-outline-gray-2 px-3 py-2.5 text-base text-ink-gray-8 hover:bg-surface-gray-1" :href="`/api/v1/announcements/${item.id}/attachment`" download>
				<Icon name="file" :size="16" class="text-ink-gray-5" />
				<span class="min-w-0 flex-1 truncate">{{ item.attachment_name }}</span>
				<Icon name="download" :size="16" class="text-ink-gray-5" />
			</a>
		</article>
	</Page>
</template>

<script setup lang="ts">
import { watchEffect } from 'vue';
import { useRoute } from 'vue-router';
import { ErrorMessage } from 'frappe-ui';
import type { Announcement } from '#lib/announcements/types.js';
import { detailWhen } from '#lib/announcements/when.js';
import { useGet } from '#lib/api/useGet.js';
import { Avatar, Icon } from '#lib/components/index.js';
import { t, tError } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import { session } from '#lib/session.js';
import { notifications } from '#lib/shell/notifications.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const route = useRoute();
const { data: item, error } = useGet<Announcement>(() => `/announcements/${route.params.id}`);

watchEffect(() => {
	const link = `/me/info/${route.params.id}`;
	const ids = notifications.rows.filter((n) => !n.read_at && n.link === link).map((n) => n.id);
	if (ids.length) notifications.read(ids);
});
</script>
