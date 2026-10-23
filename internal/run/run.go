package run

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"os/exec"
	"strings"
	"syscall"
	"time"
)

type Result struct {
	ExitCode int
	Stdout   string
	Stderr   string
	Duration time.Duration
	Err      error
}

type Runner interface {
	Run(ctx context.Context, name string, args ...string) Result
}

type ExecRunner struct {
	Timeout time.Duration
}

func (r ExecRunner) Run(ctx context.Context, name string, args ...string) Result {
	timeout := r.Timeout
	if timeout == 0 {
		timeout = 30 * time.Second
	}

	ctx, cancel := context.WithTimeout(ctx, timeout)
	defer cancel()

	start := time.Now()
	cmd := exec.CommandContext(ctx, name, args...)

	var stdout, stderr bytes.Buffer
	cmd.Stdout = &stdout
	cmd.Stderr = &stderr

	err := cmd.Run()

	res := Result{
		Stdout:   stdout.String(),
		Stderr:   stderr.String(),
		Duration: time.Since(start),
	}

	if err == nil {
		res.ExitCode = 0
		return res
	}

	var exitErr *exec.ExitError
	if errors.As(err, &exitErr) {
		if status, ok := exitErr.Sys().(syscall.WaitStatus); ok {
			res.ExitCode = status.ExitStatus()
		} else {
			res.ExitCode = -1
		}
	} else {
		res.ExitCode = 127
	}

	res.Err = err
	return res
}

type FakeRunner struct {
	Responses map[string]Result
	Calls     []string
}

func NewFakeRunner() *FakeRunner {
	return &FakeRunner{
		Responses: map[string]Result{},
	}
}

func (f *FakeRunner) Add(key string, res Result) {
	if f.Responses == nil {
		f.Responses = map[string]Result{}
	}
	f.Responses[key] = res
}

func (f *FakeRunner) Run(ctx context.Context, name string, args ...string) Result {
	key := name
	if len(args) > 0 {
		key = name + " " + strings.Join(args, " ")
	}

	f.Calls = append(f.Calls, key)

	if res, ok := f.Responses[key]; ok {
		return res
	}
	if res, ok := f.Responses[name]; ok {
		return res
	}

	return Result{
		ExitCode: 127,
		Err:      fmt.Errorf("command not found: %s", name),
	}
}
