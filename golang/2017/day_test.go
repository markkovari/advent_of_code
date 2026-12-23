package main

import (
	"os"
	"testing"
	"fmt"

	"github.com/markkovari/advent_of_code/golang/2017/day01"
	"github.com/markkovari/advent_of_code/golang/2017/day02"
	"github.com/markkovari/advent_of_code/golang/2017/day03"
	"github.com/markkovari/advent_of_code/golang/2017/day04"
	"github.com/markkovari/advent_of_code/golang/2017/day05"
	"github.com/markkovari/advent_of_code/golang/2017/day06"
	"github.com/markkovari/advent_of_code/golang/2017/day07"
	"github.com/markkovari/advent_of_code/golang/2017/day08"
	"github.com/markkovari/advent_of_code/golang/2017/day09"
	"github.com/markkovari/advent_of_code/golang/2017/day10"
	"github.com/markkovari/advent_of_code/golang/2017/day11"
	"github.com/markkovari/advent_of_code/golang/2017/day12"
	"github.com/markkovari/advent_of_code/golang/2017/day13"
	"github.com/markkovari/advent_of_code/golang/2017/day14"
	"github.com/markkovari/advent_of_code/golang/2017/day15"
	"github.com/markkovari/advent_of_code/golang/2017/day16"
	"github.com/markkovari/advent_of_code/golang/2017/day17"
	"github.com/markkovari/advent_of_code/golang/2017/day18"
	"github.com/markkovari/advent_of_code/golang/2017/day19"
	"github.com/markkovari/advent_of_code/golang/2017/day20"
	"github.com/markkovari/advent_of_code/golang/2017/day21"
	"github.com/markkovari/advent_of_code/golang/2017/day22"
	"github.com/markkovari/advent_of_code/golang/2017/day23"
	"github.com/markkovari/advent_of_code/golang/2017/day24"
	"github.com/markkovari/advent_of_code/golang/2017/day25"
)

func TestDay01(t *testing.T) {
	d := day01.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 1))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 1044)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 1054)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay02(t *testing.T) {
	d := day02.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 2))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 43074)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 280)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay03(t *testing.T) {
	d := day03.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 3))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 480)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 349975)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay04(t *testing.T) {
	d := day04.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 4))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 325)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 119)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay05(t *testing.T) {
	d := day05.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 5))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 351282)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 24568703)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay06(t *testing.T) {
	d := day06.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 6))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 7864)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 1695)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay07(t *testing.T) {
	d := day07.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 7))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", "vmpywg")
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 1674)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay08(t *testing.T) {
	d := day08.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 8))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 4902)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 7037)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay09(t *testing.T) {
	d := day09.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 9))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 23588)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 10045)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay10(t *testing.T) {
	d := day10.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 10))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 1935)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", "dc7e7dee710d4c7201ce42713e6b8359")
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay11(t *testing.T) {
	d := day11.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 11))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 643)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 1471)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay12(t *testing.T) {
	d := day12.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 12))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 113)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 202)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay13(t *testing.T) {
	d := day13.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 13))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 1640)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 3960702)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay14(t *testing.T) {
	d := day14.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 14))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 8074)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 1212)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay15(t *testing.T) {
	d := day15.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 15))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 619)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 290)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay16(t *testing.T) {
	d := day16.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 16))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", "cknmidebghlajpfo")
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", "cbolhmkgfpenidaj")
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay17(t *testing.T) {
	d := day17.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 17))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 1244)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 11162912)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay18(t *testing.T) {
	d := day18.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 18))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 9423)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 7620)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay19(t *testing.T) {
	d := day19.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 19))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", "UICRNSDOK")
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 16064)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay20(t *testing.T) {
	d := day20.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 20))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 125)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 461)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay21(t *testing.T) {
	d := day21.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 21))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 133)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 2221990)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay22(t *testing.T) {
	d := day22.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 22))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 5322)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 2512079)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay23(t *testing.T) {
	d := day23.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 23))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 6241)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 909)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay24(t *testing.T) {
	d := day24.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 24))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 1511)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
	t.Run("Part2", func(t *testing.T) {
		got := d.Part2(inputStr)
		want := fmt.Sprintf("%v", 1471)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

func TestDay25(t *testing.T) {
	d := day25.Solver{}
	input, err := os.ReadFile(fmt.Sprintf("../../inputs/2017/%d/prod.txt", 25))
	if err != nil {
		t.Fatalf("Could not read input: %v", err)
	}
	inputStr := string(input)

	t.Run("Part1", func(t *testing.T) {
		got := d.Part1(inputStr)
		want := fmt.Sprintf("%v", 5593)
		if got != want {
			t.Errorf("got %q, want %q", got, want)
		}
	})
}

