package data

import (
	"encoding/csv"
	"fmt"
	"os"
	"strconv"
	"strings"
	"time"
)

func ParseTelemetryRecords(csvPath string) ([]TelemetryRecord, error) {
	f, err := os.Open(csvPath)
	if err != nil {
		return nil, fmt.Errorf("open CSV: %w", err)
	}
	defer f.Close()

	reader := csv.NewReader(f)

	// Skip header
	if _, err := reader.Read(); err != nil {
		return nil, fmt.Errorf("read header: %w", err)
	}

	var records []TelemetryRecord
	for {
		record, err := reader.Read()
		if err != nil {
			if strings.Contains(err.Error(), "EOF") {
				break
			}
			return nil, fmt.Errorf("read CSV row: %w", err)
		}

		if len(record) < 4 {
			continue
		}

		telemetry, err := ParseRecordToTelemetry(record)
		if err != nil {
			// Log but continue (don't fail whole batch)
			fmt.Printf("skip invalid row %v: %v\n", record, err)
			continue
		}

		records = append(records, telemetry)
	}

	return records, nil
}

func ParseRecordToTelemetry(record []string) (TelemetryRecord, error) {
	// Parse timestamp
	recordedAt, err := time.Parse("2006-01-02 15:04:05", record[0])
	if err != nil {
		return TelemetryRecord{}, fmt.Errorf("parse timestamp: %w", err)
	}

	// Parse voltage
	voltage, err := strconv.ParseFloat(record[1], 64)
	if err != nil {
		return TelemetryRecord{}, fmt.Errorf("parse voltage %s: %w", record[1], err)
	}

	// Parse temperature
	temp, err := strconv.ParseFloat(record[2], 64)
	if err != nil {
		return TelemetryRecord{}, fmt.Errorf("parse temp %s: %w", record[2], err)
	}

	return TelemetryRecord{
		RecordedAt: recordedAt,
		Voltage:    voltage,
		Temp:       temp,
		SourceFile: record[3],
	}, nil
}
