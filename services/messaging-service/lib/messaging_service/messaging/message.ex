defmodule MessagingService.Messaging.Message do
  use Ecto.Schema
  import Ecto.Changeset

  schema "messages" do
    field :content, :string
    field :message_type, Ecto.Enum, values: [:text, :file, :system]
    field :sender_id, :binary_id
    field :channel_id, :binary_id
    field :recipient_id, :binary_id  # For direct messages
    field :parent_message_id, :binary_id  # For threads
    field :metadata, :map, default: %{}
    field :is_edited, :boolean, default: false
    field :edited_at, :utc_datetime

    belongs_to :channel, MessagingService.Messaging.Channel

    timestamps()
  end

  @doc false
  def changeset(message, attrs) do
    message
    |> cast(attrs, [:content, :message_type, :sender_id, :channel_id, :recipient_id, :parent_message_id, :metadata, :is_edited, :edited_at])
    |> validate_required([:content, :message_type, :sender_id])
    |> validate_length(:content, min: 1, max: 4000)
    |> validate_channel_or_recipient()
  end

  # Custom validation: either channel_id or recipient_id must be present
  defp validate_channel_or_recipient(changeset) do
    channel_id = get_field(changeset, :channel_id)
    recipient_id = get_field(changeset, :recipient_id)

    if is_nil(channel_id) and is_nil(recipient_id) do
      add_error(changeset, :channel_id, "Either channel_id or recipient_id must be present")
    else
      changeset
    end
  end
end