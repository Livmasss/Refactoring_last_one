package data

import (
	"database/sql"
	"fmt"
)

type CsvRepository struct {
	db *sql.DB
}

func NewPostgresRepo(cfg PostgresConfig) (*CsvRepository, error) {
	connStr := fmt.Sprintf("host=%s port=%s user=%s dbname=%s sslmode=disable",
		cfg.Host, cfg.Port, cfg.User, cfg.Database)
	if cfg.Password != "" {
		connStr += fmt.Sprintf(" password=%s", cfg.Password)
	}

	db, err := sql.Open("postgres", connStr)
	if err != nil {
		return nil, fmt.Errorf("open connection: %w", err)
	}

	if err := db.Ping(); err != nil {
		db.Close()
		return nil, fmt.Errorf("ping database: %w", err)
	}

	return &CsvRepository{db: db}, nil
}

func (r *CsvRepository) InsertTelemetry(record TelemetryRecord) error {
	stmt, err := r.db.Prepare(`
        INSERT INTO telemetry_legacy(recorded_at, voltage, temp, source_file)
        VALUES ($1, $2, $3, $4)
    `)
	if err != nil {
		return fmt.Errorf("prepare insert: %w", err)
	}
	defer stmt.Close()

	_, err = stmt.Exec(record.RecordedAt, record.Voltage, record.Temp, record.SourceFile)
	return err
}

func (r *CsvRepository) Close() error {
	return r.db.Close()
}
