<!-- Employee · announcements. Unread items have a dot, a tint and a hidden "Unread" label. -->
<template>
	<PageHeader :title="t('announcements.title')" back="/me" :bell="false" />
	<div class="flex flex-col gap-3 p-4">
		<ErrorMessage v-if="error" :message="tError(error)" />
		<p v-else-if="!data" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
		<Empty v-else-if="!data.rows.length" icon="megaphone" :title="t('announcements.empty_title')" :text="t('announcements.empty_employee')" />
		<ul v-else class="divide-y divide-outline-gray-1 overflow-hidden rounded-lg border border-outline-gray-2">
			<li v-for="a in data.rows" :key="a.id" :class="!a.read && 'bg-surface-gray-1'">
				<RouterLink :to="`/me/info/${a.id}`" class="flex flex-col gap-1 px-3.5 py-3 hover:bg-surface-gray-2">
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
	</div>
</template>

<script setup lang="ts">
import { RouterLink } from 'vue-router';
import { ErrorMessage } from 'frappe-ui';
import type { Announcement } from '#lib/announcements/types.js';
import { useGet } from '#lib/api/useGet.js';
import { Empty, Icon } from '#lib/components/index.js';
import { formatAge } from '#lib/format.js';
import { t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import PageHeader from '#lib/shell/PageHeader.vue';

const { data, error } = useGet<{ rows: Announcement[] }>('/announcements');
</script>
