package utils

import (
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
)

type Position struct {
	Row, Col int
}

var numRegex = regexp.MustCompile(`-?\d+`)

func Check(err error) {
	if err != nil {
		panic(err)
	}
}

func ReadFile(year, day int) string {
	path := filepath.Join("inputs", "day"+strconv.Itoa(day)+".txt")

	data, err := os.ReadFile(path)
	Check(err)

	return string(data)
}

func ToIntGrid(input string) [][]int {
	lines := ToLines(input)
	grid := make([][]int, len(lines))

	for row, line := range lines {
		grid[row] = ToDigits(line)
	}

	return grid
}

func ToGrid(path string, startChar rune) ([][]string, Position) {
	lines := ToLines(path)

	grid := make([][]string, len(lines))
	var start Position

	for row, line := range lines {
		chars := []rune(line)
		grid[row] = make([]string, len(chars))

		for col, char := range chars {
			grid[row][col] = string(char)

			if startChar != 0 && char == startChar {
				start = Position{Row: row, Col: col}
			}
		}
	}

	return grid, start
}

func ToInt(s string) int {
	n, err := strconv.Atoi(strings.TrimSpace(s))
	Check(err)

	return n
}

func ToDigits(s string) []int {
	digits := make([]int, 0, len(s))

	for _, char := range s {
		if char >= '0' && char <= '9' {
			digits = append(digits, int(char-'0'))
		}
	}

	return digits
}

func ToLines(s string) []string {
	return strings.Split(strings.TrimSpace(s), "\n")
}

func ToBlocks(s string) ([]string, []string) {
	s = strings.ReplaceAll(s, "\r\n", "\n")
	blocks := strings.Split(strings.TrimSpace(s), "\n\n")

	if len(blocks) != 2 {
		panic("expected exactly two blocks")
	}

	return ToLines(blocks[0]), ToLines(blocks[1])
}
