/** Status words and badge tones. A status is always shown with its word. */
import type { BadgeTone } from './Badge.svelte';

const DAY: Record<string, [BadgeTone, string]> = {
	present: ['green', 'status.present'],
	late: ['yellow', 'status.late'],
	absent: ['red', 'status.absent'],
	alfa: ['red', 'status.unexcused'],
	leave: ['blue', 'status.leave'],
	permit: ['blue', 'status.personal_leave'],
	sick: ['blue', 'status.sick'],
	off: ['gray', 'status.day_off'],
	not_yet: ['gray', 'status.not_clocked_in'],
	upcoming: ['gray', 'status.upcoming']
};
const REQUEST: Record<string, BadgeTone> = { pending: 'yellow', approved: 'green', rejected: 'red', cancelled: 'gray' };

export function dayStatus(status: string): { tone: BadgeTone; key: string } {
	const [tone, key] = DAY[status] ?? ['gray', `status.${status}`];
	return { tone, key };
}

export function requestTone(status: string): BadgeTone {
	return REQUEST[status] ?? 'gray';
}
