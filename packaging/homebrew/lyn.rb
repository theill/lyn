# Homebrew cask for Lyn. Publish it in a tap repository named homebrew-lyn (so people
# can run `brew install --cask theill/lyn/lyn`) once the Lyn repository and its
# releases are public; `scripts/cask.sh` rewrites version and sha256 after a release.
cask "lyn" do
  version "0.3.0"
  sha256 "4ff25652210445eababe7dea6f048f8e0c1c38b4185d3d66eba659e2499a7742"

  url "https://github.com/theill/lyn/releases/download/v#{version}/Lyn-macOS.zip"
  name "Lyn"
  desc "Quiet, quick terminal"
  homepage "https://github.com/theill/lyn"

  depends_on macos: ">= :monterey"

  app "Lyn.app"

  zap trash: "~/Library/Application Support/Lyn"
end
