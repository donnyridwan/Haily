<!--
  Record page in the Frappe CRM style: main area (title block, tabs, tab content) on
  the left, a side panel of collapsible sections on the right. Below 1024px the side
  panel comes first, as one column. Slots: default (main), #side (SideSection list).
-->
<template>
	<div class="flex flex-col lg:min-h-[calc(100dvh-49px)] lg:flex-row">
		<div class="min-w-0 flex-1 max-lg:order-2"><slot /></div>
		<aside v-if="$slots.side" class="flex-none border-outline-gray-1 max-lg:order-1 max-lg:border-b lg:w-[340px] lg:border-l">
			<slot name="side" />
		</aside>
	</div>
</template>
