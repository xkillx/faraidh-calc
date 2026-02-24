// Heir types matching backend Rust enum
export type HeirType =
  | 'Husband'
  | 'Wife'
  | 'Father'
  | 'Mother'
  | 'PaternalGrandfather'
  | 'PaternalGrandmother'
  | 'MaternalGrandmother'
  | 'Son'
  | 'Daughter'
  | 'Grandson'
  | 'Granddaughter'
  | 'FullBrother'
  | 'FullSister'
  | 'PaternalHalfBrother'
  | 'PaternalHalfSister'
  | 'MaternalBrother'
  | 'MaternalSister'
  // Legacy UI types (will be mapped)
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

// UI-optimized heir types for selector component
export type UiHeirType =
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

// Request DTO - matching backend CalculateRequest
export interface HeirInput {
  heir_type: HeirType;
  count: number;
}

// NEW: Individual heir input with name
export interface IndividualHeirInput {
  heir_type: HeirType;
  name?: string;
  birth_order?: number;
}

export interface CalculationRequest {
  estate_amount: string;  // String in backend to preserve precision
  debt: string;
  will_amount: string;
  heirs?: HeirInput[];  // Legacy format (aggregated)
  individual_heirs?: IndividualHeirInput[];  // NEW
}

// Response DTOs - matching backend responses
export interface FractionDto {
  numerator: string;
  denominator: string;
  display: string;
}

export interface HeirDistribution {
  id: string;           // NEW
  name?: string;        // NEW
  heir_type: string;
  count: number;
  fraction: FractionDto;
  percentage: string;  // String in backend
  amount: string;      // String in backend to preserve precision
  share_type: string;
  explanation: string;
  verse_reference: string | null;
}

export interface EstateBreakdown {
  gross: string;
  debt: string;
  will: string;
  net: string;
}

export type CalculationStatus = 'completed' | 'pending' | 'failed';

export interface CalculationResponse {
  id: string;
  estate: EstateBreakdown;
  heirs: HeirDistribution[];
  status: CalculationStatus;
  has_aul: boolean;
  warnings: string[];
  created_at: string;
}

export interface CalculationDetailResponse {
  id: string;
  estate: EstateBreakdown;
  heirs: HeirDistribution[];
  status: CalculationStatus;
  warnings: string[];
  created_at: string;
  updated_at: string;
}

export interface CalculationSummary {
  id: string;
  net_estate: string;
  heir_count: number;
  status: CalculationStatus;
  created_at: string;
}

export interface PaginationMeta {
  page: number;
  limit: number;
  total: number;
  total_pages: number;
}

export interface CalculationsListResponse {
  calculations: CalculationSummary[];
  pagination: PaginationMeta;
}

export interface ErrorResponse {
  code?: string;
  message: string;
  errors?: ValidationError[];
  request_id?: string;
  timestamp?: string;
}

export interface ValidationError {
  field: string;
  message: string;
}

export interface HealthResponse {
  status: string;
  version?: string;
  database: string;
  timestamp: string;
}

// Helper type for UI estate data
export interface UiEstateData {
  estate_amount: number;
  debt: number;
  will_amount: number;
}

// Helper type for UI heir selection
export interface UiHeirInput {
  type: UiHeirType;
  count: number;
  names?: string[];
}

// Legacy export compatibility
export type LegacyHeirDistribution = {
  heir_type: string;
  count: number;
  fraction_numerator: number;
  fraction_denominator: number;
  percentage: number;
  amount: number;
  quranic_reference?: string;
  fiqh_explanation?: string;
};
