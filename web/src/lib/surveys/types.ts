/** API shapes for surveys (server/src/routes/surveys.rs). */
export type QuestionKind = 'choice' | 'text' | 'scale';
export type Question = { id: number; kind: QuestionKind; prompt: string; options: string[]; required: boolean };
export type SurveyStatus = 'draft' | 'open' | 'closed';
type Base = {
	id: number;
	title: string;
	description: string;
	location_id: number | null;
	location_name: string | null;
	anonymous: boolean;
	status: SurveyStatus;
	closes_on: string | null;
	question_count: number;
};
export type AdminSurvey = Base & { answered: number; audience: number };
export type MySurvey = Base & { answered: boolean };
export type SurveyDetail<T = AdminSurvey | MySurvey> = T & { questions: Question[] };
export type QuestionResult = {
	id: number;
	kind: QuestionKind;
	prompt: string;
	count: number;
	tally?: [string, number][];
	average?: number | null;
	answers?: { name?: string | null; value: string }[];
};
export type Results = { survey: AdminSurvey; answered: number; audience: number; questions: QuestionResult[]; pending?: { name: string }[] };

/** The builder's working copy of a survey. */
export type Draft = {
	title: string;
	description: string;
	location_id: string;
	anonymous: boolean;
	closes_on: string;
	questions: { kind: QuestionKind; prompt: string; options: string; required: boolean }[];
};
