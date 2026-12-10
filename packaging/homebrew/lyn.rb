# Homebrew cask for Lyn, published in the theill/homebrew-lyn tap:
#   brew install --cask theill/lyn/lyn
# `scripts/cask.sh` rewrites version and sha256 after a release and updates the tap.
cask "lyn" do
  version "0.4.1"
  sha256 "66e0336ee7afc23b1925c370f38bd4debc6740eb3bb97e74db055506f8a5bbeb"

  url "https://github.com/theill/lyn/releases/download/v#{version}/Lyn-macOS.zip"
  name "Lyn"
  desc "Quiet, quick terminal"
  homepage "https://github.com/theill/lyn"

  depends_on macos: :monterey

  app "Lyn.app"

  zap trash: "~/Library/Application Support/Lyn"
end
