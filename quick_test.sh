#!/bin/bash

# Quick test script that creates a project and shows where it is

set -e

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
NC='\033[0m'

echo -e "${BLUE}Creating test project...${NC}"

# Create project with timestamp
PROJECT_NAME="leetcode-test-$(date +%H%M%S)"
cargo new "$PROJECT_NAME" --lib > /dev/null 2>&1
cd "$PROJECT_NAME"

echo -e "${BLUE}Testing CLI...${NC}"

# Generate a couple solutions
../cli/target/debug/leet new https://leetcode.com/problems/two-sum/ > /dev/null 2>&1
../cli/target/debug/leet new https://leetcode.com/problems/add-two-numbers/ > /dev/null 2>&1

# Quick verification
if cargo check > /dev/null 2>&1; then
    echo -e "${GREEN}✅ Test successful!${NC}"
else
    echo "❌ Test failed"
    exit 1
fi

echo
echo -e "${PURPLE}📁 Project created at: $(pwd)${NC}"
echo -e "${PURPLE}📝 Inspect with: cd $(basename $(pwd))${NC}"
echo
echo "Files created:"
ls -1 src/