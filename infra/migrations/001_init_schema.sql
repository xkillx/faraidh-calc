-- FaraidhCalc Database Schema
-- MySQL 8.0

-- Enable UTF-8 support for Indonesian text
SET NAMES utf8mb4;
SET CHARACTER SET utf8mb4;

-- Calculations table
CREATE TABLE IF NOT EXISTS calculations (
    id CHAR(36) PRIMARY KEY,
    estate_amount DECIMAL(18,2) NOT NULL CHECK (estate_amount >= 0),
    debt DECIMAL(18,2) NOT NULL DEFAULT 0 CHECK (debt >= 0),
    will_amount DECIMAL(18,2) NOT NULL DEFAULT 0 CHECK (will_amount >= 0),
    net_estate DECIMAL(18,2) NOT NULL CHECK (net_estate >= 0),
    status ENUM('pending', 'completed', 'failed') NOT NULL DEFAULT 'pending',
    user_id CHAR(36) NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    INDEX idx_created_at (created_at),
    INDEX idx_user_id (user_id),
    INDEX idx_status (status)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Heirs table
CREATE TABLE IF NOT EXISTS heirs (
    id CHAR(36) PRIMARY KEY,
    calculation_id CHAR(36) NOT NULL,
    heir_type ENUM(
        'husband',
        'wife',
        'father',
        'mother',
        'grandfather',
        'grandmother',
        'son',
        'daughter',
        'grandson',
        'granddaughter',
        'full_brother',
        'full_sister',
        'paternal_brother',
        'paternal_sister',
        'maternal_brother',
        'maternal_sister'
    ) NOT NULL,
    count INT NOT NULL CHECK (count > 0),
    is_alive BOOLEAN NOT NULL DEFAULT TRUE,
    metadata JSON NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,

    FOREIGN KEY (calculation_id) REFERENCES calculations(id) ON DELETE CASCADE,
    INDEX idx_calculation_id (calculation_id),
    INDEX idx_heir_type (heir_type)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Results table
CREATE TABLE IF NOT EXISTS results (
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

-- Audit logs table
CREATE TABLE IF NOT EXISTS audit_logs (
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
