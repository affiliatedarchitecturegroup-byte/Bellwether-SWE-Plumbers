defmodule WorkflowService.Workflow.Item do
  use Ecto.Schema
  import Ecto.Changeset

  schema "items" do
    field :name, :string
    field :description, :string
    field :assignee_id, :binary_id
    field :due_date, :utc_datetime
    field :priority, Ecto.Enum, values: [:low, :normal, :high, :urgent]
    field :status, :string
    field :position, :integer
    field :group_id, :binary_id
    field :board_id, :binary_id
    field :custom_fields, :map, default: %{}
    field :time_estimate, :integer  # in minutes
    field :time_spent, :integer     # in minutes

    belongs_to :group, WorkflowService.Workflow.Group
    belongs_to :board, WorkflowService.Workflow.Board

    timestamps()
  end

  @doc false
  def changeset(item, attrs) do
    item
    |> cast(attrs, [:name, :description, :assignee_id, :due_date, :priority, :status, :position, :group_id, :board_id, :custom_fields, :time_estimate, :time_spent])
    |> validate_required([:name, :group_id, :board_id])
    |> validate_length(:name, min: 1, max: 200)
    |> validate_length(:description, max: 2000)
    |> validate_number(:position, greater_than_or_equal_to: 0)
    |> validate_number(:time_estimate, greater_than_or_equal_to: 0)
    |> validate_number(:time_spent, greater_than_or_equal_to: 0)
  end
end