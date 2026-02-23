-- Drop existing tables
DROP TABLE IF EXISTS audit_logs;
DROP TABLE IF EXISTS results;
DROP TABLE IF EXISTS heirs;
DROP TABLE IF EXISTS calculations;

-- Recreate calculations table (same structure)
CREATE TABLE calculations (
    id CHAR(36) PRIMARY KEY,
    estate_amount VARCHAR(50) NOT NULL,
    debt VARCHAR(50) NOT NULL DEFAULT '0',
    will_amount VARCHAR(50) NOT NULL DEFAULT '0',
    net_estate VARCHAR(50) NOT NULL,
    status ENUM('pending', 'completed', 'failed') NOT NULL DEFAULT 'pending',
    user_id CHAR(36) NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    INDEX idx_created_at (created_at),
    INDEX idx_user_id (user_id),
    INDEX idx_status (status)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Individual heirs table (NEW: one row per person)
CREATE TABLE heirs (
    id CHAR(36) PRIMARY KEY,
    calculation_id CHAR(36) NOT NULL,
    heir_type ENUM(
        'husband', 'wife', 'father', 'mother',
        'grandfather', 'grandmother',
        'son', 'daughter',
        'grandson', 'granddaughter',
        'full_brother', 'full_sister',
        'paternal_brother', 'paternal_sister',
        'maternal_brother', 'maternal_sister'
    ) NOT NULL,
    heir_name VARCHAR(255) NULL,
    is_alive BOOLEAN NOT NULL DEFAULT TRUE,
    birth_order INT NULL,
    metadata JSON NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (calculation_id) REFERENCES calculations(id) ON DELETE CASCADE,
    INDEX idx_calculation_id (calculation_id),
    INDEX idx_heir_type (heir_type),
    INDEX idx_calculation_type (calculation_id, heir_type)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Results table (unchanged - stores aggregated results)
CREATE TABLE results (
    id CHAR(36) PRIMARY KEY,
    calculation_id CHAR(36) NOT NULL,
    heir_type VARCHAR(50) NOT NULL,
    count INT NOT NULL,
    share_numerator INT NOT NULL,
    share_denominator INT NOT NULL,
    share_fraction DECIMAL(10,6) NOT NULL,
    amount DECIMAL(18,2) NOT NULL CHECK (amount >= 0),
    quranic_verse VARCHAR(255) NULL,
    fiqh_rule VARCHAR(255) NULL,
    explanation TEXT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (calculation_id) REFERENCES calculations(id) ON DELETE CASCADE,
    INDEX idx_calculation_id (calculation_id),
    INDEX idx_heir_type (heir_type)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Audit logs table (unchanged)
CREATE TABLE audit_logs (
    id CHAR(36) PRIMARY KEY,
    calculation_id CHAR(36) NULL,
    action VARCHAR(100) NOT NULL,
    previous_state JSON NULL,
    new_state JSON NULL,
    performed_by VARCHAR(100) NULL,
    performed_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (calculation_id) REFERENCES calculations(id) ON DELETE SET NULL,
    INDEX idx_calculation_id (calculation_id),
    INDEX idx_action (action),
    INDEX idx_performed_at (performed_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
