<!-- Employee · announcements. Unread items have a dot, a tint and a hidden "Unread" label. Back arrow on phone only (a sidebar item on laptop). -->
<template>
	<PageHeader :title="t('announcements.title')" :back="viewport.phone ? '/me' : undefined" :bell="false" />
	<Page size="narrow">
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!data" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<Empty v-else-if="!data.rows.length" icon="megaphone" :title="t('announcements.empty_title')" :text="t('announcements.empty_employee')" />
		<ul v-else class="divide-y divide-outline-gray-1 border-y border-outline-gray-1">
			<li v-for="a in data.rows" :key="a.id">
				<RouterLink :to="`/me/info/${a.id}`" :class="['-mx-2 flex flex-col gap-1 rounded px-2 py-3 hover:bg-surface-gray-2', !a.read && 'bg-surface-gray-1']">
					<span class="flex items-center gap-1.5">
						<template v-if="!a.read">
							<span class="size-[7px] flex-none rounded-full bg-surface-blue-6" aria-hidden="true"></span>
							<span class="sr-only">{{ t('announcements.unread') }}</span>
						</template>
						<span :class="['min-w-0 flex-1 truncate text-base text-ink-gray-8', !a.read && 'font-medium']">{{ a.title }}</span>
						<span class="flex-none text-sm text-ink-gray-5">{{ formatAge(a.created_at, session.tz) }}</span>
					</span>
					<span class="line-clamp-2 text-p-sm text-ink-gray-7">{{ a.body }}</span>
					<span class="inline-flex items-center gap-1.5 text-sm text-ink-gray-5">
						<Icon :name="a.location_id ? 'building' : 'users'" :size="12" />
						{{ a.location_name ?? t('announcements.all_employees') }}
						<Icon v-if="a.attachment_name" name="paperclip" :size="12" />
					</span>
				</RouterLink>
			</li>
		</ul>
	</Page>
</template>

<script setup lang="ts">
import { RouterLink } from 'vue-router';
import { ErrorMessage } from 'frappe-ui';
import type { Announcement } from '#lib/announcements/types.js';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon } from '#lib/components/index.js';
import { formatAge } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { Page } from '#lib/layout/index.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';
import { viewport } from '#lib/viewport.js';

const { data, error } = useGet<{ rows: Announcement[] }>('/announcements');
</script>
