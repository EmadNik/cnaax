package rules

import (
	"io/fs"
	"os"
	"path/filepath"
	"strings"

	"github.com/cnaax/cnaax/internal/model"
	"gopkg.in/yaml.v3"
)

func LoadDir(dir string) ([]model.Rule, error) {
	var rules []model.Rule

	err := filepath.WalkDir(dir, func(path string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}

		if d.IsDir() {
			return nil
		}

		ext := strings.ToLower(filepath.Ext(path))
		if ext != ".yaml" && ext != ".yml" {
			return nil
		}

		data, err := os.ReadFile(path)
		if err != nil {
			return err
		}

		var rule model.Rule
		if err := yaml.Unmarshal(data, &rule); err != nil {
			return err
		}

		rule.Severity = model.ParseSeverity(string(rule.Severity))
		rule.ChangeRisk = model.ParseRisk(string(rule.ChangeRisk))
		rule.LockoutRisk = model.ParseRisk(string(rule.LockoutRisk))

		rules = append(rules, rule)
		return nil
	})

	return rules, err
}
