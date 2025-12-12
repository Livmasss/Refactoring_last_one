package main

import (
	"encoding/csv"
	"fmt"
	"io"
	"math/rand"
	"os"
	"path/filepath"
	"refac/csv-generator/data"
	"time"
)

func createMeasurementCsv(repo *data.CsvRepository) error {
	f, path, err := _createFileCsv()
	if err != nil {
		return fmt.Errorf("create CSV: %w", err)
	}
	defer f.Close()

	if err := _populateCsvMeasurement(f, path); err != nil {
		return err
	}

	if err := f.Sync(); err != nil {
		return fmt.Errorf("sync: %w", err)
	}

	return copyCsvToPostgres(path, repo)
}

func _populateCsvMeasurement(w io.Writer, sourcePath string) error {
	writer := csv.NewWriter(w)
	defer writer.Flush()

	if err := writer.Write([]string{"recorded_at", "voltage", "temp", "source_file"}); err != nil {
		return fmt.Errorf("write header: %w", err)
	}

	voltage := _generateVoltage()
	temp := _generateTemp()

	if err := writer.Write([]string{
		time.Now().Format("2006-01-02 15:04:05"),
		fmt.Sprintf("%.2f", voltage),
		fmt.Sprintf("%.2f", temp),
		sourcePath,
	}); err != nil {
		return fmt.Errorf("write row: %w", err)
	}

	if err := writer.Error(); err != nil {
		return fmt.Errorf("flush: %w", err)
	}

	return nil
}

func _generateVoltage() float64 {
	return 3.2 + rand.Float64()*(12.6-3.2)
}

func _generateTemp() float64 {
	return -50.0 + rand.Float64()*(80.0+50.0)
}

func _createFileCsv() (*os.File, string, error) {
	outDir := getEnvDef("CSV_OUT_DIR", "/data/csv")
	startTime := time.Now().Format("20060102_150405")
	fileName := fmt.Sprintf("telemetry_%s.csv", startTime)
	fullpath := filepath.Join(outDir, fileName)

	if err := os.MkdirAll(outDir, 0755); err != nil {
		return nil, "", err
	}

	f, err := os.Create(fullpath)
	return f, fullpath, err
}

func copyCsvToPostgres(csvPath string, repo *data.CsvRepository) error {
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

	for {
		record, err := reader.Read()
		if err != nil {
			if err.Error() == "EOF" {
				break
			}
			return fmt.Errorf("read CSV row: %w", err)
		}
		copySingleTelemetryToPostgres(record, len(header), repo)
	}

	return nil
}

func copySingleTelemetryToPostgres(record []string, recordLength int, repo *data.CsvRepository) {
	if len(record) < recordLength {
		return
	}

	telemetry, err := data.ParseRecordToTelemetry(record)
	if err != nil {
		// Log but continue (don't fail whole batch)
		fmt.Printf("skip invalid row %v: %v\n", record, err)
		return
	}
	repo.InsertTelemetry(telemetry)
}
