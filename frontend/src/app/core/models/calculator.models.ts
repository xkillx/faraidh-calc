export interface HeirInput {
  type: HeirType;
  count: number;
}

export type HeirType =
  | 'husband'
  | 'wife'
  | 'son'
  | 'daughter'
  | 'father'
  | 'mother'
  | 'paternal_grandfather'
  | 'full_sister'
  | 'paternal_half_sister'
  | 'maternal_half_sibling';

export interface CalculationRequest {
  estate_amount: number;
  debt?: number;
  will_amount?: number;
  heirs: HeirInput[];
}

export interface HeirDistribution {
  heir_type: string;
  count: number;
  fraction_numerator: number;
  fraction_denominator: number;
  percentage: number;
  amount: number;
  quranic_reference?: string;
  fiqh_explanation?: string;
}

export interface CalculationResponse {
  id: string;
  estate_amount: number;
  debt: number;
  will_amount: number;
  net_estate: number;
  distributions: HeirDistribution[];
  created_at: string;
}

export interface ErrorResponse {
  error: string;
  message: string;
  details?: Record<string, string[]>;
}

export interface PaginationMeta {
  page: number;
  limit: number;
  total: number;
  total_pages: number;
}

export interface CalculationsListResponse {
  calculations: CalculationResponse[];
  meta: PaginationMeta;
}
