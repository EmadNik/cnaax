package policy

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strings"

	"github.com/cnaax/cnaax/internal/model"
	"gopkg.in/yaml.v3"
)

func LoadDir(dir string) (map[string]model.Profile, error) {
	profiles := map[string]model.Profile{}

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

		var p model.Profile
		if err := yaml.Unmarshal(data, &p); err != nil {
			return err
		}

		// Folded description scalars keep a trailing newline; normalize it
		// so listings and JSON output stay clean.
		p.Description = strings.TrimSpace(p.Description)

		if err := p.Validate(); err != nil {
			return fmt.Errorf("%s: %w", path, err)
		}

		if _, exists := profiles[p.Name]; exists {
			return fmt.Errorf("duplicate profile name %q in %s", p.Name, path)
		}

		profiles[p.Name] = p
		return nil
	})

	return profiles, err
}

func ResolveRules(p model.Profile, profiles map[string]model.Profile, ruleIDs map[string]bool) ([]string, error) {
	visited := map[string]bool{}
	visiting := map[string]bool{}
	out := []string{}
	seen := map[string]bool{}

	var walk func(name string) error
	walk = func(name string) error {
		if visiting[name] {
			return fmt.Errorf("circular profile inheritance involving %q", name)
		}
		if visited[name] {
			return nil
		}

		profile, ok := profiles[name]
		if !ok {
			return fmt.Errorf("unknown profile %q", name)
		}

		visiting[name] = true
		defer func() { visiting[name] = false }()

		for _, parent := range profile.Inherits {
			if err := walk(parent); err != nil {
				return err
			}
		}

		for _, ruleID := range profile.Rules {
			ruleID = strings.TrimSpace(ruleID)
			if ruleID == "" {
				continue
			}
			if !ruleIDs[ruleID] {
				return fmt.Errorf("profile %q references unknown rule %q", name, ruleID)
			}
			if seen[ruleID] {
				continue
			}
			seen[ruleID] = true
			out = append(out, ruleID)
		}

		visited[name] = true
		return nil
	}

	if err := walk(p.Name); err != nil {
		return nil, err
	}

	return out, nil
}
