<script lang="ts">
	import { page } from '$app/state';
	import { formatRupiah, formatTime, t } from '#lib/i18n/index.svelte.js';
	import {
		Badge,
		Button,
		Icon,
		LanguageSwitcher,
		Sidebar,
		TabBar,
		ThemeSwitcher,
		adminNav,
		adminTabs,
		employeeTabs,
		iconNames
	} from '#lib/components/index.js';
	import type { BadgeTone } from '#lib/components/Badge.svelte';

	const variants = ['primary', 'secondary', 'gray', 'ghost', 'danger'] as const;
	const sizes = ['sm', 'md', 'lg'] as const;
	const badges: { tone: BadgeTone; key: string }[] = [
		{ tone: 'green', key: 'status.present' },
		{ tone: 'red', key: 'status.absent' },
		{ tone: 'yellow', key: 'status.pending' },
		{ tone: 'blue', key: 'status.leave' },
		{ tone: 'gray', key: 'status.day_off' },
		{ tone: 'yellow', key: 'status.late' },
		{ tone: 'red', key: 'status.rejected' },
		{ tone: 'green', key: 'status.approved' }
	];

	const sampleNav = $derived(
		adminNav.map((item) => (item.key === 'requests' ? { ...item, count: 5 } : item))
	);
	const sampleTime = new Date(Date.UTC(2026, 11, 10, 1, 0));
</script>

<svelte:head>
	<title>{t('gallery.title')} · {t('app.name')}</title>
</svelte:head>

<main class="gallery">
	<header class="head">
		<div>
			<a class="back" href="/"><Icon name="arrowLeft" size={14} />{t('gallery.back_home')}</a>
			<h1>{t('gallery.title')}</h1>
			<p class="lead">{t('gallery.lead')}</p>
		</div>
		<div class="switchers">
			<LanguageSwitcher />
			<ThemeSwitcher />
		</div>
	</header>

	<section>
		<h2>{t('gallery.buttons')}</h2>
		<div class="button-grid">
			<span></span>
			{#each sizes as size (size)}
				<span class="col-head">{t(`gallery.size_${size}`)}</span>
			{/each}
			{#each variants as variant (variant)}
				<span class="row-head">{t(`gallery.variant_${variant}`)}</span>
				{#each sizes as size (size)}
					<span><Button {variant} {size}>{t('common.button')}</Button></span>
				{/each}
			{/each}
		</div>
		<div class="inline">
			<Button variant="primary" size="md" icon="plus">{t('common.save')}</Button>
			<Button variant="gray" size="md" icon="filter">{t('gallery.variant_gray')}</Button>
			<Button variant="secondary" size="md" iconEnd="chevronDown">{t('common.continue')}</Button>
			<Button variant="primary" size="md" disabled>{t('common.save')}</Button>
		</div>
	</section>

	<section>
		<h2>{t('gallery.badges')}</h2>
		<div class="inline">
			{#each badges as badge (badge.key)}
				<Badge tone={badge.tone} label={t(badge.key)} />
			{/each}
		</div>
		<div class="inline samples">
			<span>{t('gallery.sample_amount')}: <span class="mono">{formatRupiah(4350000)}</span></span>
			<span
				>{t('gallery.sample_time')}:
				<span class="mono">{formatTime(sampleTime, 'Asia/Jakarta')}</span></span
			>
		</div>
	</section>

	<section>
		<h2>{t('gallery.icons')} <span class="icon-count mono">{iconNames.length}</span></h2>
		<ul class="icons">
			{#each iconNames as name (name)}
				<li>
					<Icon {name} size={20} />
					<code>{name}</code>
				</li>
			{/each}
		</ul>
	</section>

	<section class="nav-demos">
		<div>
			<h2>{t('gallery.sidebar')}</h2>
			<div class="sidebar-frame">
				<Sidebar
					business={{ name: t('gallery.sample_business'), initials: 'TM' }}
					items={sampleNav}
					current="/"
					setup={{ done: 4, total: 6, next: t('gallery.sample_setup_next'), href: page.url.pathname }}
					account={{ name: t('gallery.sample_user'), initials: 'HW', mode: 'business' }}
				/>
			</div>
		</div>
		<div class="tabbars">
			<h2>{t('gallery.tabbar_employee')}</h2>
			<div class="phone-frame"><TabBar items={employeeTabs} current="/me" /></div>
			<h2>{t('gallery.tabbar_admin')}</h2>
			<div class="phone-frame"><TabBar items={adminTabs} current="/requests" /></div>
		</div>
	</section>
</main>

<style>
	.gallery {
		max-width: 1120px;
		margin: 0 auto;
		padding: 24px 16px 64px;
		display: flex;
		flex-direction: column;
		gap: 32px;
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		align-items: flex-end;
		gap: 16px;
	}
	.back {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--text-secondary);
		font-size: var(--text-13);
		text-decoration: none;
	}
	h1 {
		margin: 8px 0 4px;
		font-size: var(--text-24);
		line-height: var(--lh-24);
		letter-spacing: var(--ls-24);
		font-weight: var(--weight-medium);
	}
	h2 {
		margin: 0 0 12px;
		font-size: var(--text-14);
		line-height: var(--lh-14);
		font-weight: var(--weight-medium);
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.lead {
		margin: 0;
		color: var(--text-secondary);
	}
	.switchers {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}
	section {
		padding: 20px;
		background: var(--bg-surface);
		border: 1px solid var(--border-default);
		border-radius: var(--radius-card);
	}
	.button-grid {
		display: grid;
		grid-template-columns: 100px repeat(3, auto);
		justify-content: start;
		align-items: center;
		gap: 12px 24px;
		margin-bottom: 16px;
		overflow-x: auto;
	}
	.col-head,
	.row-head {
		color: var(--text-secondary);
		font-size: var(--text-12);
	}
	.inline {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 12px 20px;
	}
	.samples {
		margin-top: 16px;
		color: var(--text-secondary);
		font-size: var(--text-13);
	}
	.samples .mono {
		color: var(--text-primary);
	}
	.icon-count {
		padding: 1px 6px;
		border-radius: 4px;
		background: var(--bg-muted);
		color: var(--text-body);
		font-size: var(--text-11);
	}
	.icons {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(104px, 1fr));
		gap: 8px;
	}
	.icons li {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		padding: 12px 4px;
		border-radius: var(--radius-md);
		background: var(--bg-subtle);
		color: var(--icon-primary);
	}
	.icons code {
		font-family: var(--font-mono);
		font-size: var(--text-11);
		color: var(--text-secondary);
	}
	.nav-demos {
		display: flex;
		flex-wrap: wrap;
		gap: 32px;
	}
	.sidebar-frame {
		height: 640px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		overflow: hidden;
		width: max-content;
	}
	.tabbars {
		flex: 1;
		min-width: 0;
		max-width: 390px;
	}
	.phone-frame {
		width: 100%;
		max-width: 390px;
		margin-bottom: 24px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		overflow: hidden;
	}
</style>
