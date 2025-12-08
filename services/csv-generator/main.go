package main

import (
	"database/sql"
	"encoding/csv"
	"fmt"
	"log"
	"math/rand"
	"os"
	"path/filepath"
	"strconv"
	"time"

	_ "github.com/lib/pq"
)

func getEnvDef(name, def string) string {
	if v := os.Getenv(name); v != "" {
		return v
	}
	return def
}

func generateAndCopy() error {
	outDir := getEnvDef("CSV_OUT_DIR", "/data/csv")
	ts := time.Now().Format("20060102_150405")
	fn := fmt.Sprintf("telemetry_%s.csv", ts)
	fullpath := filepath.Join(outDir, fn)

	if err := os.MkdirAll(outDir, 0755); err != nil {
		return fmt.Errorf("mkdir: %w", err)
	}

	f, err := os.Create(fullpath)
	if err != nil {
		return fmt.Errorf("create CSV: %w", err)
	}
	defer f.Close()

	writer := csv.NewWriter(f)
	defer writer.Flush()

	// Header
	writer.Write([]string{"recorded_at", "voltage", "temp", "source_file"})

	voltage := 3.2 + rand.Float64()*(12.6-3.2)
	temp := -50.0 + rand.Float64()*(80.0+50.0)
	writer.Write([]string{
		time.Now().Format("2006-01-02 15:04:05"),
		fmt.Sprintf("%.2f", voltage),
		fmt.Sprintf("%.2f", temp),
		fn,
	})

	return copyToPostgres(fullpath)
}

func copyToPostgres(csvPath string) error {
	pghost := getEnvDef("PGHOST", "db")
	pgport := getEnvDef("PGPORT", "5432")
	pguser := getEnvDef("PGUSER", "monouser")
	pgpass := os.Getenv("PGPASSWORD")
	pgdb := getEnvDef("PGDATABASE", "monolith")

	connStr := fmt.Sprintf("host=%s port=%s user=%s dbname=%s sslmode=disable",
		pghost, pgport, pguser, pgdb)
	if pgpass != "" {
		connStr += fmt.Sprintf(" password=%s", pgpass)
	}

	db, err := sql.Open("postgres", connStr)
	if err != nil {
		return fmt.Errorf("connect postgres: %w", err)
	}
	defer db.Close()

	if err := db.Ping(); err != nil {
		return fmt.Errorf("ping postgres: %w", err)
	}

	f, err := os.Open(csvPath)
	if err != nil {
		return fmt.Errorf("open CSV: %w", err)
	}
	defer f.Close()

	reader := csv.NewReader(f)
	header, err := reader.Read()
	if err != nil {
		return fmt.Errorf("read header: %w", err)
	}

	stmt, err := db.Prepare(`
		INSERT INTO telemetry_legacy(recorded_at, voltage, temp, source_file)
		VALUES ($1, $2, $3, $4)
	`)
	if err != nil {
		return fmt.Errorf("prepare statement: %w", err)
	}
	defer stmt.Close()

	for {
		record, err := reader.Read()
		if err != nil {
			if err.Error() == "EOF" {
				break
			}
			return fmt.Errorf("read CSV row: %w", err)
		}

		if len(record) < len(header) {
			continue
		}

		_, err = stmt.Exec(record[0], record[1], record[2], record[3])
		if err != nil {
			return fmt.Errorf("insert row: %w", err)
		}
	}

	return nil
}

func main() {
	rand.Seed(time.Now().UnixNano())

	periodStr := getEnvDef("GEN_PERIOD_SEC", "300")
	period, _ := strconv.Atoi(periodStr)
	if period <= 0 {
		period = 300
	}

	log.Println("[csv-generator] started, period:", period, "s")

	for {
		if err := generateAndCopy(); err != nil {
			log.Printf("[csv-generator] error: %v\n", err)
		} else {
			log.Printf("[csv-generator] telemetry inserted successfully\n")
		}
		time.Sleep(time.Duration(period) * time.Second)
	}
}
