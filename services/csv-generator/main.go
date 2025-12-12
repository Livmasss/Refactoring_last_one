package main

import (
	"log"
	"math/rand"
	"os"
	"refac/csv-generator/data"
	"strconv"
	"time"

	_ "github.com/lib/pq"
)

func main() {
	rand.Seed(time.Now().UnixNano())

	var repo, err = initiateRepository()

	if (err != nil) || (repo == nil) {
		log.Fatalf("[csv-generator] failed to connect to Postgres: %v\n", err)
	}

	startMainLoop(repo)
}

func initiateRepository() (*data.CsvRepository, error) {
	postgresConfig := data.PostgresConfig{
		Host:     getEnvDef("PGHOST", "db"),
		Port:     getEnvDef("PGPORT", "5432"),
		User:     getEnvDef("PGUSER", "monouser"),
		Password: os.Getenv("PGPASSWORD"),
		Database: getEnvDef("PGDATABASE", "monolith"),
	}

	return data.NewPostgresRepo(postgresConfig)
}

func startMainLoop(repo *data.CsvRepository) {
	periodStr := getEnvDef("GEN_PERIOD_SEC", "300")
	period, _ := strconv.Atoi(periodStr)
	if period <= 0 {
		period = 300
	}

	log.Println("[csv-generator] started, period:", period, "s")

	for {
		if err := createMeasurementCsv(repo); err != nil {
			log.Printf("[csv-generator] error: %v\n", err)
		} else {
			log.Printf("[csv-generator] telemetry inserted successfully\n")
		}
		time.Sleep(time.Duration(period) * time.Second)
	}
}

func getEnvDef(name, def string) string {
	if v := os.Getenv(name); v != "" {
		return v
	}
	return def
}
