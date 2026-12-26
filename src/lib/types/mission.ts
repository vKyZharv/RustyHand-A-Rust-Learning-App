export interface Requirement {
  label: string;
  test_name: string;
}

export interface MissionSummary {
  id: string;
  chapter: number;
  chapter_roman: string;
  chapter_title: string;
  title: string;
  points: number;
}

export interface MissionView extends MissionSummary {
  subtitle: string;
  promotion: string;
  brief: string;
  lesson: string;
  hints: string[];
  steward_note: string;
  starter_code: string;
  requirements: Requirement[];
  examples: string;
  docs_why: string;
  docs_how: string;
  docs_under_the_hood: string;
  steward_tips: string[];
}

export interface AuditResult {
  name: string;
  passed: boolean;
}

export interface RunResult {
  compiled: boolean;
  all_passed: boolean;
  elapsed_ms: number;
  audits: AuditResult[];
  failure_details: string;
  stderr: string;
}

export interface Requirement {
  label: string;
  test_name: string;
}

export interface MissionSummary {
  id: string;
  chapter: number;
  order: number;
  is_capstone: boolean;
  chapter_roman: string;
  chapter_title: string;
  title: string;
  points: number;
}

export interface MissionView {
  id: string;
  chapter: number;
  order: number;
  is_capstone: boolean;
  chapter_roman: string;
  chapter_title: string;
  title: string;
  subtitle: string;
  points: number;
  promotion: string;
  brief: string;
  examples: string;
  lesson: string;
  docs_why: string;
  docs_how: string;
  docs_under_the_hood: string;
  hints: string[];
  steward_note: string;
  steward_tips: string[];
  starter_code: string;
  requirements: Requirement[];
}

export interface AuditResult {
  name: string;
  passed: boolean;
}

export interface RunResult {
  compiled: boolean;
  all_passed: boolean;
  elapsed_ms: number;
  audits: AuditResult[];
  failure_details: string;
  stderr: string;
}
