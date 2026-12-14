<!--
  First-run setup wizard. Steps 1–2 are collected here and sent together to
  POST /setup (which signs the owner in); steps 3–6 save through the settings and
  employee endpoints and can be skipped. `?step=N` resumes a step, `?step=done`
  shows the summary.
-->
<template>
	<FinishScreen v-if="step === FINISH" :sent="sent" />
	<div v-else class="flex min-h-dvh bg-surface-base">
		<aside class="sticky top-0 hidden h-dvh w-[280px] flex-none flex-col overflow-hidden border-r border-outline-gray-2 bg-surface-gray-1 p-7 md:flex lg:w-[340px]">
			<div class="flex items-center gap-2">
				<span class="grid size-7 place-items-center rounded-4 bg-surface-gray-10 text-ink-base"><Icon name="building" :size="15" /></span>
				<span class="text-lg-semibold text-ink-gray-9">{{ t('setup.brand') }}</span>
			</div>
			<div class="flex flex-col gap-1.5 pb-7 pt-10">
				<h2 class="text-xl-semibold text-ink-gray-9">{{ t('setup.intro_title') }}</h2>
				<p class="text-p-sm text-ink-gray-5">{{ t('setup.intro_text') }}</p>
			</div>
			<ol>
				<li v-for="(key, idx) in KEYS" :key="key" class="flex gap-3" :aria-current="railState(idx + 1) === 'current' ? 'step' : undefined">
					<span class="flex w-7 flex-none flex-col items-center">
						<span
							:class="[
								'grid size-7 place-items-center rounded-full border',
								railState(idx + 1) === 'upcoming' ? 'border-outline-gray-3 bg-surface-base text-ink-gray-5' : 'border-transparent bg-surface-gray-10 text-ink-base'
							]"
						>
							<Icon v-if="railState(idx + 1) === 'done'" name="check" :size="14" />
							<span v-else class="font-mono text-sm">{{ idx + 1 }}</span>
						</span>
						<span v-if="idx < 5" :class="['h-6 w-px', railState(idx + 1) === 'done' ? 'bg-surface-gray-10' : 'bg-surface-gray-4']"></span>
					</span>
					<span class="flex flex-col gap-px pt-1">
						<span :class="['flex items-center gap-1.5 text-base', railState(idx + 1) === 'upcoming' ? 'text-ink-gray-5' : 'text-ink-gray-8', railState(idx + 1) === 'current' && 'font-medium']">
							<RouterLink v-if="!needsSetup && idx >= 2" class="hover:underline" :to="`/setup?step=${idx + 1}`">{{ t(`setup.step_${key}`) }}</RouterLink>
							<template v-else>{{ t(`setup.step_${key}`) }}</template>
							<span v-if="idx < 2" class="rounded-1 bg-surface-gray-3 px-1.5 text-2xs font-medium text-ink-gray-6">{{ t('setup.required') }}</span>
						</span>
						<span class="text-sm text-ink-gray-4">{{ t(`setup.sub_${key}`) }}</span>
					</span>
				</li>
			</ol>
			<p class="mt-auto flex items-center gap-2 text-sm text-ink-gray-5"><Icon name="lock" :size="13" />{{ t('setup.footer') }}</p>
		</aside>

		<main class="flex min-w-0 flex-1 flex-col">
			<div class="flex h-14 items-center gap-2.5 px-4 md:h-16 md:gap-3.5 md:px-8">
				<div class="flex gap-1" role="progressbar" aria-valuemin="1" aria-valuemax="6" :aria-valuenow="step" :aria-label="t('setup.progress_label', { n: step })">
					<span v-for="(key, idx) in KEYS" :key="key" :class="['h-1 w-5 rounded-full md:w-7', railState(idx + 1) === 'upcoming' ? 'bg-surface-gray-3' : 'bg-surface-gray-10']"></span>
				</div>
				<span class="font-mono text-sm text-ink-gray-5">{{ step }}/6</span>
				<span class="flex-1"></span>
				<Button v-if="!needsSetup" variant="ghost" route="/" :label="t('setup.save_later')" />
			</div>

			<div class="flex flex-1 justify-center px-4 pb-6 pt-2 md:items-center md:px-6 md:pb-3 md:pt-8">
				<div class="flex w-full max-w-[520px] flex-col gap-6 md:gap-8">
					<div class="flex flex-col gap-2">
						<span class="pb-1 font-mono text-xs uppercase tracking-wider text-ink-gray-5">
							{{ step >= 3 ? t('setup.step_tag_optional', { n: step }) : t('setup.step_tag', { n: step }) }}
						</span>
						<h1 class="text-2xl-semibold text-ink-gray-9 md:text-3xl-semibold">{{ t(TITLES[step][0]) }}</h1>
						<p class="text-p-base text-ink-gray-5">{{ t(TITLES[step][1]) }}</p>
					</div>
					<Step1Business v-if="step === 1" v-model:draft="business" @next="go(2)" />
					<Step2Admin v-else-if="step === 2" v-model:draft="admin" :error="adminError" @next="createAccount" />
					<Step3Location v-else-if="step === 3" v-model:busy="busy" @done="go(4)" />
					<Step4Hours v-else-if="step === 4" v-model:busy="busy" @done="go(5)" />
					<Step5Leave v-else-if="step === 5" v-model:busy="busy" @done="go(6)" />
					<Step6Employees v-else-if="step === 6" v-model:busy="busy" v-model:sent="sent" v-model:show-links="showLinks" @done="go(FINISH)" @empty="skip" @location="go(3)" />
				</div>
			</div>

			<div class="sticky bottom-0 flex h-16 items-center gap-1 border-t md:gap-2 border-outline-gray-1 bg-surface-base px-4 md:h-[72px] md:px-8">
				<!-- Phone: arrow only, so back, skip and the main button fit on one line. -->
				<Button v-if="step === 2 || step > 3" size="md" :disabled="busy" :label="viewport.phone ? undefined : t('common.back')" :aria-label="t('common.back')" @click="go(step - 1)">
					<template #prefix><Icon name="arrowLeft" /></template>
				</Button>
				<span class="flex-1"></span>
				<Button v-if="step >= 3 && !(step === 6 && showLinks)" variant="ghost" size="md" :disabled="busy" :label="t('setup.skip')" @click="skip" />
				<Button variant="solid" size="md" type="submit" form="step-form" :loading="busy" :label="step === 6 && !showLinks ? t('setup.finish_invite') : t('common.continue')">
					<template #suffix><Icon :name="step === 6 && !showLinks ? 'check' : 'arrowRight'" /></template>
				</Button>
			</div>
		</main>
	</div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { RouterLink, useRoute, useRouter } from 'vue-router';
import { Button } from 'frappe-ui';
import { ApiError, post, upload } from '#lib/api/client.js';
import Icon from '#lib/components/Icon.vue';
import { toast } from '#lib/components/toast.js';
import { i18n, t, tError } from '#lib/i18n/index.js';
import { session, type SessionInfo } from '#lib/session.js';
import FinishScreen from '#lib/setup/FinishScreen.vue';
import { rememberAlsoEmployee } from '#lib/setup/own-employee.js';
import Step1Business from '#lib/setup/Step1Business.vue';
import Step2Admin from '#lib/setup/Step2Admin.vue';
import Step3Location from '#lib/setup/Step3Location.vue';
import Step4Hours from '#lib/setup/Step4Hours.vue';
import Step5Leave from '#lib/setup/Step5Leave.vue';
import Step6Employees from '#lib/setup/Step6Employees.vue';
import type { AdminDraft, BusinessDraft } from '#lib/setup/types.js';
import { viewport } from '#lib/viewport.js';

const KEYS = ['business', 'admin', 'location', 'hours', 'leave', 'employees'] as const;
const FINISH = 7;
const TITLES: Record<number, [string, string]> = {
	1: ['setup.business_title', 'setup.business_text'],
	2: ['setup.admin_title', 'setup.admin_text'],
	3: ['setup.location_title', 'setup.location_text'],
	4: ['setup.hours_title', 'setup.hours_text'],
	5: ['setup.leave_title', 'setup.leave_text'],
	6: ['setup.employees_title', 'setup.employees_text']
};

const route = useRoute();
const router = useRouter();
const business = ref<BusinessDraft>({ name: '', timezone: 'Asia/Jakarta', logo: null, logoUrl: null });
const admin = ref<AdminDraft>({ name: '', login: '', password: '', confirm: '', alsoEmployee: true });
const adminError = ref<{ code: string; field?: string } | null>(null);
const busy = ref(false);
const sent = ref(0);
const showLinks = ref(false);

const needsSetup = computed(() => !!session.pub?.needs_setup);
const raw = computed(() => (typeof route.query.step === 'string' ? route.query.step : null));
const stateOf = (key: string) => session.info?.setup.steps.find((s) => s.key === key)?.state ?? 'todo';

const step = computed(() => {
	if (needsSetup.value) return raw.value === '2' && business.value.name.trim() ? 2 : 1;
	if (raw.value === 'done') return FINISH;
	const n = Number(raw.value);
	if (n >= 3 && n <= 6) return n;
	const todo = KEYS.findIndex((k, i) => i >= 2 && stateOf(k) === 'todo');
	return todo >= 0 ? todo + 1 : FINISH;
});

// Signed-in employees and already finished setups don't belong here (checked on arrival only,
// so finishing the last step inside the wizard still shows the summary).
onMounted(() => {
	const user = session.user;
	if (needsSetup.value || !user) return;
	if (!user.is_admin) router.replace('/me');
	else if (session.info?.setup.complete && raw.value !== 'done') router.replace('/');
});

function go(n: number) {
	showLinks.value = false;
	router.push(`/setup?step=${n === FINISH ? 'done' : n}`);
}

function railState(i: number): 'done' | 'current' | 'upcoming' {
	if (i === step.value) return 'current';
	if (i <= 2) return needsSetup.value ? (i < step.value ? 'done' : 'upcoming') : 'done';
	return stateOf(KEYS[i - 1]) === 'done' ? 'done' : 'upcoming';
}

async function createAccount() {
	busy.value = true;
	adminError.value = null;
	try {
		await post<SessionInfo>('/setup', {
			business_name: business.value.name.trim(),
			timezone: business.value.timezone,
			locale: i18n.locale,
			admin_name: admin.value.name.trim(),
			login: admin.value.login.trim(),
			password: admin.value.password
		});
		rememberAlsoEmployee(admin.value.alsoEmployee);
		if (business.value.logo) {
			await upload('/settings/business/logo', { file: business.value.logo }).catch((err) =>
				toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error')
			);
		}
		await session.load();
		go(3);
	} catch (err) {
		adminError.value = err instanceof ApiError ? { code: err.code, field: err.field } : { code: 'unknown' };
		if (adminError.value.code === 'setup.already_done') await session.load();
	} finally {
		busy.value = false;
	}
}

async function skip() {
	busy.value = true;
	try {
		await post(`/setup/steps/${KEYS[step.value - 1]}/skip`);
		await session.refresh();
		go(step.value + 1);
	} catch (err) {
		toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
	} finally {
		busy.value = false;
	}
}
</script>
