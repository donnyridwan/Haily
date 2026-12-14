import { describe, expect, it } from 'vitest';
import { missingRequired, toBody } from './logic.js';
import type { Draft, Question } from './types.js';

describe('survey builder', () => {
	it('turns the draft into the API body', () => {
		const d: Draft = {
			title: ' Ukuran seragam ',
			description: '',
			location_id: '3',
			anonymous: true,
			closes_on: '',
			questions: [
				{ kind: 'choice', prompt: 'Ukuran baju', options: 'Ya, setuju\n Tidak \n\n', required: true },
				{ kind: 'scale', prompt: 'Nyaman?', options: 'ignored', required: false }
			]
		};
		expect(toBody(d)).toEqual({
			title: 'Ukuran seragam',
			description: null,
			location_id: 3,
			anonymous: true,
			closes_on: null,
			questions: [
				{ kind: 'choice', prompt: 'Ukuran baju', options: ['Ya, setuju', 'Tidak'], required: true },
				{ kind: 'scale', prompt: 'Nyaman?', options: [], required: false }
			]
		});
	});
});

describe('answering', () => {
	const qs: Question[] = [
		{ id: 1, kind: 'choice', prompt: 'a', options: ['S'], required: true },
		{ id: 2, kind: 'text', prompt: 'b', options: [], required: true },
		{ id: 3, kind: 'scale', prompt: 'c', options: [], required: false }
	];
	it('lists required questions without an answer', () => {
		expect(missingRequired(qs, { 1: 'S', 2: '  ' })).toEqual([2]);
		expect(missingRequired(qs, { 1: 'S', 2: '30' })).toEqual([]);
	});
});
