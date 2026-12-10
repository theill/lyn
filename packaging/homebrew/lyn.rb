# Homebrew cask for Lyn, published in the theill/homebrew-lyn tap:
#   brew install --cask theill/lyn/lyn
# `scripts/cask.sh` rewrites version and sha256 after a release and updates the tap.
cask "lyn" do
  version "0.4.2"
  sha256 "7e21dd6f99115a2dc254d0d2723b3a6f740933194ee655354e2fad7ff0a58457"

  url "https://github.com/theill/lyn/releases/download/v#{version}/Lyn-macOS.zip"
  name "Lyn"
  desc "Quiet, quick terminal"
  homepage "https://github.com/theill/lyn"

  depends_on macos: :monterey

  app "Lyn.app"

  zap trash: "~/Library/Application Support/Lyn"
end
