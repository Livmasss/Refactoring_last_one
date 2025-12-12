package data

import "time"

type TelemetryRecord struct {
	RecordedAt time.Time `csv:"recorded_at"`
	Voltage    float64   `csv:"voltage"`
	Temp       float64   `csv:"temp"`
	SourceFile string    `csv:"source_file"`
}
