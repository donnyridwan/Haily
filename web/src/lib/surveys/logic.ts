/** Survey form helpers. The server validates everything again. */
import type { Draft, Question } from './types.js';

/** Builder draft -> POST/PUT /surveys body. Choice options are typed comma-separated. */
export function toBody(d: Draft) {
	return {
		title: d.title.trim(),
		description: d.description.trim() || null,
		location_id: d.location_id ? Number(d.location_id) : null,
		anonymous: d.anonymous,
		closes_on: d.closes_on || null,
		questions: d.questions.map((q) => ({
			kind: q.kind,
			prompt: q.prompt.trim(),
			options:
				q.kind === 'choice'
					? q.options
							.split(',')
							.map((o) => o.trim())
							.filter(Boolean)
					: [],
			required: q.required
		}))
	};
}

/** Ids of required questions that still have no answer. */
export function missingRequired(questions: Question[], answers: Record<number, string>): number[] {
	return questions.filter((q) => q.required && !answers[q.id]?.trim()).map((q) => q.id);
}
