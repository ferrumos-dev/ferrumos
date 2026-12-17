"""Check the linked GitHub Project tasks from a trusted pull_request_target event."""

import json
import os
import sys
import urllib.request
from pathlib import Path


PULL_REQUEST = """
query($owner: String!, $repo: String!, $number: Int!) {
  repository(owner: $owner, name: $repo) {
    pullRequest(number: $number) {
      state mergedAt baseRefName headRefOid reviewDecision author { login }
      latestOpinionatedReviews(first: 100) {
        pageInfo { hasNextPage }
        nodes { author { login } authorAssociation state submittedAt commit { oid } }
      }
      closingIssuesReferences(first: 50) {
        pageInfo { hasNextPage }
        nodes {
          number state repository { nameWithOwner }
          projectItems(first: 20, includeArchived: false) {
            pageInfo { hasNextPage }
            nodes {
              id
              project {
                id url closed
                field(name: "Status") {
                  ... on ProjectV2SingleSelectField { id options { id name } }
                }
              }
              fieldValueByName(name: "Status") {
                ... on ProjectV2ItemFieldSingleSelectValue { optionId name }
              }
            }
          }
        }
      }
    }
  }
}
"""

SET_DONE = """
mutation($project: ID!, $item: ID!, $field: ID!, $done: String!) {
  updateProjectV2ItemFieldValue(input: {
    projectId: $project, itemId: $item, fieldId: $field,
    value: { singleSelectOptionId: $done }
  }) {
    projectV2Item {
      id
      fieldValueByName(name: "Status") {
        ... on ProjectV2ItemFieldSingleSelectValue { optionId }
      }
    }
  }
}
"""


def graphql(query, variables):
    payload = json.dumps({"query": query, "variables": variables}).encode()
    request = urllib.request.Request(
        "https://api.github.com/graphql",
        data=payload,
        headers={"Authorization": "Bearer " + os.environ["PROJECT_TOKEN"],
                 "Content-Type": "application/json"},
    )
    with urllib.request.urlopen(request, timeout=30) as response:
        result = json.load(response)
    if result.get("errors"):
        raise ValueError("GitHub rejected the request. Check project access and API limits.")
    return result["data"]


def complete(connection):
    # A truncated page could hide an untracked issue or a blocking review.
    if connection["pageInfo"]["hasNextPage"]:
        raise ValueError("Too many linked items to validate safely. Split the pull request.")
    return connection["nodes"]


def approved(pr):
    if pr["reviewDecision"] in ("CHANGES_REQUESTED", "REVIEW_REQUIRED"):
        return False
    return any(
        review["state"] == "APPROVED"
        and review["authorAssociation"] in {"MEMBER", "COLLABORATOR", "OWNER"}
        and review["author"] and review["author"] != pr["author"]
        and review["commit"] and review["commit"]["oid"] == pr["headRefOid"]
        and review["submittedAt"] <= pr["mergedAt"]
        for review in complete(pr["latestOpinionatedReviews"])
    )


def plan_updates(pr, repository, project_url):
    """Validate every issue before sending the first mutation."""
    if pr["baseRefName"] != "main" or pr["state"] not in ("OPEN", "MERGED"):
        raise ValueError("Expected an open or merged pull request targeting main.")
    merged = pr["state"] == "MERGED"
    if merged and not approved(pr):
        raise ValueError("A team member must approve the final revision before merge.")
    issues = complete(pr["closingIssuesReferences"])
    if not issues:
        raise ValueError("Link an issue in Development or add Closes #123 to the PR description.")

    updates = []
    for issue in issues:
        number = issue["number"]
        if issue["repository"]["nameWithOwner"] != repository:
            raise ValueError("Only issues in this repository can be updated.")
        matches = [item for item in complete(issue["projectItems"])
                   if item["project"] and item["project"]["url"] == project_url]
        if len(matches) != 1 or matches[0]["project"]["closed"]:
            raise ValueError(f"Add issue #{number} to the configured project as an active item.")
        item = matches[0]
        project = item["project"]
        field = project["field"] or {}
        options = {o["name"].casefold(): o["id"] for o in field.get("options", [])}
        if not {"in progress", "done"} <= options.keys():
            raise ValueError("Status must provide In Progress and Done options.")
        current = (item["fieldValueByName"] or {}).get("optionId")
        if merged and current == options["done"]:
            print(f"#{number} is already Done.")
            continue
        if current != options["in progress"] or (not merged and issue["state"] != "OPEN"):
            raise ValueError(f"Expected an active In Progress task for issue #{number}.")
        print(f"#{number} is In Progress.")
        if merged:
            updates.append((number, {"project": project["id"], "item": item["id"],
                                     "field": field["id"], "done": options["done"]}))
    return updates


def main():
    if not os.getenv("PROJECT_TOKEN") or not os.getenv("PROJECT_URL"):
        raise ValueError("Configure the PROJECT_TOKEN secret and PROJECT_URL variable in Actions.")
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))
    repository = os.environ["GITHUB_REPOSITORY"]
    owner, repo = repository.split("/")
    data = graphql(PULL_REQUEST, {"owner": owner, "repo": repo, "number": event["number"]})
    pr = data["repository"]["pullRequest"]
    # A queued or retried check must never finish work for a different revision.
    if pr["headRefOid"] != event["pull_request"]["head"]["sha"]:
        raise ValueError("The pull request revision changed. Check the latest run.")
    if (pr["state"] == "MERGED") != bool(event["pull_request"]["merged"]):
        raise ValueError("The pull request state changed. Check the latest run.")
    project_url = os.environ["PROJECT_URL"].strip().rstrip("/")
    for number, variables in plan_updates(pr, repository, project_url):
        result = graphql(SET_DONE, variables)["updateProjectV2ItemFieldValue"]["projectV2Item"]
        status = result["fieldValueByName"] or {}
        if result["id"] != variables["item"] or status.get("optionId") != variables["done"]:
            raise ValueError(f"GitHub did not confirm Done for issue #{number}.")
        print(f"#{number} moved to Done.")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, TypeError, OSError) as error:
        sys.exit(f"Project check failed: {error}")
